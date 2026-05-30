use std::fmt;
use std::io;

/// Everything that can go wrong while compiling or running a match.
#[derive(Debug)]
pub enum GlobError {
    /// The pattern was empty or only slashes.
    EmptyPattern,
    /// A `{` was never closed.
    UnclosedBrace { offset: usize },
    /// A brace group held an empty alternative such as `a{,b}`.
    EmptyAlternative { offset: usize },
    /// A character class was opened but never closed.
    UnclosedClass { offset: usize },
    /// Brace expansion produced more variants than the limit allows.
    ExpansionLimit { limit: usize },
    /// Reading a directory failed.
    Io(io::Error),
}

impl fmt::Display for GlobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlobError::EmptyPattern => write!(f, "pattern is empty"),
            GlobError::UnclosedBrace { offset } => write!(f, "unclosed '{{' at byte {offset}"),
            GlobError::EmptyAlternative { offset } => {
                write!(f, "empty brace alternative at byte {offset}")
            }
            GlobError::UnclosedClass { offset } => write!(f, "unclosed '[' at byte {offset}"),
            GlobError::ExpansionLimit { limit } => {
                write!(f, "brace expansion exceeded {limit} variants")
            }
            GlobError::Io(err) => write!(f, "io error: {err}"),
        }
    }
}

impl std::error::Error for GlobError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            GlobError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for GlobError {
    fn from(err: io::Error) -> Self {
        GlobError::Io(err)
    }
}
