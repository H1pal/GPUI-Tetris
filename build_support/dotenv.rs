//! Minimal `.env` parsing shared by `build.rs` and its tests.
//!
//! Supported syntax: `KEY=value`, optional `export` prefix, `#` comment lines,
//! single or double quotes, and a trailing ` # comment` after a value. The last
//! definition of a key wins. Values are trimmed and trailing `/` removed.

/// Trims whitespace and trailing slashes; returns `None` when nothing is left.
pub fn normalize(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Reads `key` from the contents of a `.env` file.
pub fn lookup(contents: &str, key: &str) -> Option<String> {
    let mut found = None;
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let name = name.trim();
        let name = name.strip_prefix("export ").unwrap_or(name).trim();
        if name == key {
            found = parse_value(value);
        }
    }
    found
}

fn parse_value(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if let Some(&quote) = bytes.first()
        && (quote == b'"' || quote == b'\'')
        && let Some(end) = trimmed[1..].find(quote as char)
    {
        return normalize(&trimmed[1..1 + end]);
    }
    let value = match trimmed.split_once(" #") {
        Some((value, _)) => value.trim_end(),
        None => trimmed,
    };
    normalize(value)
}
