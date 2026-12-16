use gmatch::error::GlobError;
use gmatch::glob::{compile_all, expand_braces, matches_any, Glob};

#[test]
fn braces_expand_to_variants() {
    let variants = expand_braces("src/*.{rs,toml}").unwrap();
    assert_eq!(variants, vec!["src/*.rs", "src/*.toml"]);
}

#[test]
fn nested_braces_expand() {
    let variants = expand_braces("{a,b{1,2}}/x").unwrap();
    assert_eq!(variants, vec!["a/x", "b1/x", "b2/x"]);
}

#[test]
fn unclosed_brace_is_reported() {
    let err = expand_braces("src/{a,b").unwrap_err();
    assert!(matches!(err, GlobError::UnclosedBrace { .. }));
}

#[test]
fn empty_alternative_is_reported() {
    let err = expand_braces("src/{a,}").unwrap_err();
    assert!(matches!(err, GlobError::EmptyAlternative { .. }));
}

#[test]
fn single_star_stays_inside_one_segment() {
    let glob = Glob::new("src/*.rs").unwrap();
    assert!(glob.is_match("src/main.rs"));
    assert!(!glob.is_match("src/bin/tool.rs"));
}

#[test]
fn double_star_crosses_segments() {
    let glob = Glob::new("src/**/*.rs").unwrap();
    assert!(glob.is_match("src/main.rs"));
    assert!(glob.is_match("src/bin/tool.rs"));
    assert!(!glob.is_match("tests/tool.rs"));
}

#[test]
fn deep_star_matches_empty_segment_run() {
    let glob = Glob::new("a/**/z").unwrap();
    assert!(glob.is_match("a/z"));
    assert!(glob.is_match("a/b/c/z"));
    assert!(!glob.is_match("a/b/c/y"));
}

#[test]
fn deep_star_alone_matches_every_path() {
    let glob = Glob::new("**").unwrap();
    assert!(glob.is_match("anything/at/all.txt"));
    assert!(glob.is_match("top.txt"));
}

#[test]
fn classes_and_questions_match_single_characters() {
    let glob = Glob::new("host[0-9]?.conf").unwrap();
    assert!(glob.is_match("host7a.conf"));
    assert!(!glob.is_match("host7ab.conf"));
}

#[test]
fn negated_class_rejects_listed_characters() {
    let glob = Glob::new("config[!0-9]").unwrap();
    assert!(glob.is_match("configa"));
    assert!(!glob.is_match("config4"));
}

#[test]
fn compile_all_matches_any_variant() {
    let globs = compile_all("ssh/**/{config,config.d}").unwrap();
    assert!(matches_any(&globs, "ssh/host/config"));
    assert!(matches_any(&globs, "ssh/host/config.d"));
    assert!(!matches_any(&globs, "ssh/host/known_hosts"));
}

#[test]
fn unclosed_class_is_reported() {
    let err = Glob::new("src/[abc").unwrap_err();
    assert!(matches!(err, GlobError::UnclosedClass { .. }));
}
