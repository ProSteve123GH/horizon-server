//! `whitelist-bypass.txt` parsing, copied from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:582-606`.
//!
//! This is pure string logic: no game state, files or graphics dependencies.

/// Parse the lines of `whitelist-bypass.txt`: one lowercase UUID prefix per line, `#` starts a
/// comment. A prefix must be a dashed UUID start of at least 8 characters, so a typo cannot open
/// the whitelist to everybody.
pub fn parse_whitelist_bypass(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if line.is_empty() {
            continue;
        }
        if line.len() < 8
            || line.len() > 36
            || !line
                .chars()
                .all(|c| c.is_ascii_hexdigit() || c == '-')
        {
            return Err(format!(
                "whitelist-bypass.txt line {}: {line:?} is not a UUID prefix",
                n + 1
            ));
        }
        out.push(line);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_comments_and_normalizes_case() {
        let text = "# Floodgate\n  00000000-0000-0000-0009- # prefix\n\nABCDEF01-\n";
        assert_eq!(
            parse_whitelist_bypass(text).unwrap(),
            vec!["00000000-0000-0000-0009-".to_owned(), "abcdef01-".to_owned()]
        );
    }

    #[test]
    fn rejects_short_or_invalid_prefixes() {
        assert!(parse_whitelist_bypass("1234\n").is_err());
        assert!(parse_whitelist_bypass("zzzzzzzz\n").is_err());
        assert!(parse_whitelist_bypass("x".repeat(37).as_str()).is_err());
    }
}
