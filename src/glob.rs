//! Pattern compilation and matching: braces first, then segments.

use crate::error::GlobError;

/// Upper bound on how many variants one brace pattern may produce.
pub const MAX_VARIANTS: usize = 512;

#[derive(Debug, Clone, PartialEq)]
enum ClassItem {
    Single(char),
    Range(char, char),
}

impl ClassItem {
    fn matches(&self, candidate: char) -> bool {
        match self {
            ClassItem::Single(expected) => *expected == candidate,
            ClassItem::Range(start, end) => *start <= candidate && candidate <= *end,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Literal(char),
    AnyOne,
    AnyRun,
    Class { negated: bool, items: Vec<ClassItem> },
}

#[derive(Debug, Clone, PartialEq)]
enum Segment {
    Deep,
    Tokens(Vec<Token>),
}

/// A compiled glob pattern.
#[derive(Debug, Clone)]
pub struct Glob {
    segments: Vec<Segment>,
}

/// Expand `{a,b}` groups, including nested ones, into plain patterns.
pub fn expand_braces(pattern: &str) -> Result<Vec<String>, GlobError> {
    let mut variants = Vec::new();
    expand_into(pattern, &mut variants)?;
    Ok(variants)
}

fn expand_into(pattern: &str, out: &mut Vec<String>) -> Result<(), GlobError> {
    let mut depth = 0usize;
    let mut open = 0usize;
    for (index, ch) in pattern.char_indices() {
        match ch {
            '{' => {
                if depth == 0 {
                    open = index;
                }
                depth += 1;
            }
            '}' => {
                if depth == 0 {
                    return Err(GlobError::UnclosedBrace { offset: index });
                }
                depth -= 1;
                if depth == 0 {
                    let head = &pattern[..open];
                    let body = &pattern[open + 1..index];
                    let tail = &pattern[index + 1..];
                    for alternative in split_alternatives(body, open)? {
                        let next = format!("{head}{alternative}{tail}");
                        expand_into(&next, out)?;
                    }
                    return Ok(());
                }
            }
            _ => {}
        }
    }
    if depth > 0 {
        return Err(GlobError::UnclosedBrace { offset: open });
    }
    if out.len() >= MAX_VARIANTS {
        return Err(GlobError::ExpansionLimit { limit: MAX_VARIANTS });
    }
    out.push(pattern.to_string());
    Ok(())
}

fn split_alternatives(body: &str, base: usize) -> Result<Vec<String>, GlobError> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (index, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                if depth == 0 {
                    return Err(GlobError::UnclosedBrace { offset: base + index });
                }
                depth -= 1;
            }
            ',' if depth == 0 => {
                parts.push(body[start..index].to_string());
                start = index + 1;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(GlobError::UnclosedBrace { offset: base });
    }
    parts.push(body[start..].to_string());
    if parts.iter().any(|part| part.is_empty()) {
        return Err(GlobError::EmptyAlternative { offset: base });
    }
    Ok(parts)
}

impl Glob {
    /// Compile a single pattern; braces must already be expanded.
    pub fn new(pattern: &str) -> Result<Self, GlobError> {
        let mut segments = Vec::new();
        for part in pattern.split('/') {
            if part.is_empty() {
                continue;
            }
            if part == "**" {
                segments.push(Segment::Deep);
            } else {
                segments.push(Segment::Tokens(parse_tokens(part)?));
            }
        }
        if segments.is_empty() {
            return Err(GlobError::EmptyPattern);
        }
        Ok(Glob { segments })
    }

    /// Match a `/`-separated relative path.
    pub fn is_match(&self, path: &str) -> bool {
        let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        match_segments(&self.segments, &parts)
    }
}

/// Expand braces, then compile every resulting variant.
pub fn compile_all(pattern: &str) -> Result<Vec<Glob>, GlobError> {
    let mut globs = Vec::new();
    for variant in expand_braces(pattern)? {
        globs.push(Glob::new(&variant)?);
    }
    Ok(globs)
}

/// True when any compiled variant matches the path.
pub fn matches_any(globs: &[Glob], path: &str) -> bool {
    globs.iter().any(|glob| glob.is_match(path))
}

fn parse_tokens(part: &str) -> Result<Vec<Token>, GlobError> {
    let chars: Vec<char> = part.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        match chars[index] {
            '*' => {
                tokens.push(Token::AnyRun);
                index += 1;
            }
            '?' => {
                tokens.push(Token::AnyOne);
                index += 1;
            }
            '[' => {
                let mut cursor = index + 1;
                let negated = cursor < chars.len() && (chars[cursor] == '!' || chars[cursor] == '^');
                if negated {
                    cursor += 1;
                }
                let mut items = Vec::new();
                let mut closed = false;
                while cursor < chars.len() {
                    if chars[cursor] == ']' && !items.is_empty() {
                        closed = true;
                        break;
                    }
                    if cursor + 2 < chars.len() && chars[cursor + 1] == '-' && chars[cursor + 2] != ']'
                    {
                        items.push(ClassItem::Range(chars[cursor], chars[cursor + 2]));
                        cursor += 3;
                    } else {
                        items.push(ClassItem::Single(chars[cursor]));
                        cursor += 1;
                    }
                }
                if !closed {
                    return Err(GlobError::UnclosedClass { offset: index });
                }
                tokens.push(Token::Class { negated, items });
                index = cursor + 1;
            }
            literal => {
                tokens.push(Token::Literal(literal));
                index += 1;
            }
        }
    }
    Ok(tokens)
}

fn match_tokens(tokens: &[Token], text: &[char]) -> bool {
    match tokens.first() {
        None => text.is_empty(),
        Some(Token::AnyRun) => (0..=text.len()).any(|skip| match_tokens(&tokens[1..], &text[skip..])),
        Some(Token::AnyOne) => !text.is_empty() && match_tokens(&tokens[1..], &text[1..]),
        Some(Token::Literal(expected)) => {
            !text.is_empty() && text[0] == *expected && match_tokens(&tokens[1..], &text[1..])
        }
        Some(Token::Class { negated, items }) => {
            if text.is_empty() {
                return false;
            }
            let hit = items.iter().any(|item| item.matches(text[0]));
            if hit == *negated {
                false
            } else {
                match_tokens(&tokens[1..], &text[1..])
            }
        }
    }
}

fn match_segments(segments: &[Segment], parts: &[&str]) -> bool {
    match segments.first() {
        None => parts.is_empty(),
        Some(Segment::Deep) => {
            (0..=parts.len()).any(|skip| match_segments(&segments[1..], &parts[skip..]))
        }
        Some(Segment::Tokens(tokens)) => {
            if parts.is_empty() {
                return false;
            }
            let chars: Vec<char> = parts[0].chars().collect();
            match_tokens(tokens, &chars) && match_segments(&segments[1..], &parts[1..])
        }
    }
}
