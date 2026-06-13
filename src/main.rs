use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gmatch::error::GlobError;
use gmatch::glob::{compile_all, matches_any};

const USAGE: &str = "\
usage: gmatch <pattern> [--root <dir>] [--dirs] [--count]

  <pattern>     glob pattern, braces allowed: src/**/*.{rs,toml}
  --root <dir>  directory to walk, default is the current directory
  --dirs        also report matching directories
  --count       print the match count instead of the paths
";

struct Options {
    pattern: String,
    root: PathBuf,
    dirs: bool,
    count: bool,
}

fn parse_args(args: Vec<String>) -> Result<Options, String> {
    let mut pattern: Option<String> = None;
    let mut root = PathBuf::from(".");
    let mut dirs = false;
    let mut count = false;
    let mut rest = args.into_iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--root" => {
                let value = rest.next().ok_or("--root needs a directory")?;
                root = PathBuf::from(value);
            }
            "--dirs" => dirs = true,
            "--count" => count = true,
            flag if flag.starts_with("--") => return Err(format!("unknown flag {flag}")),
            value => {
                if pattern.is_some() {
                    return Err("expected a single pattern".to_string());
                }
                pattern = Some(value.to_string());
            }
        }
    }
    match pattern {
        Some(pattern) => Ok(Options { pattern, root, dirs, count }),
        None => Err("missing pattern".to_string()),
    }
}

fn collect_paths(root: &Path, dirs: bool) -> Result<Vec<String>, GlobError> {
    let mut found = Vec::new();
    let mut pending = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = pending.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if file_type.is_dir() {
                if dirs {
                    found.push(relative.clone());
                }
                pending.push((entry.path(), relative));
            } else if file_type.is_file() {
                found.push(relative);
            }
        }
    }
    Ok(found)
}

fn run(options: &Options) -> Result<usize, GlobError> {
    let globs = compile_all(&options.pattern)?;
    let mut matched: Vec<String> = collect_paths(&options.root, options.dirs)?
        .into_iter()
        .filter(|path| matches_any(&globs, path))
        .collect();
    matched.sort();
    matched.dedup();
    if options.count {
        println!("{}", matched.len());
    } else {
        for path in &matched {
            println!("{path}");
        }
    }
    Ok(matched.len())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg.as_str() == "--help" || arg.as_str() == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let options = match parse_args(args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("gmatch: {message}");
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(0) => ExitCode::from(1),
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("gmatch: {err}");
            ExitCode::from(2)
        }
    }
}
