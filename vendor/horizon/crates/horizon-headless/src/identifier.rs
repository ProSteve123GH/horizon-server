//! Minecraft identifier parsing, copied from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:759-770`.

/// `Identifier.tryParse`: `namespace:path`, or a path in the `minecraft` namespace.
pub fn parse_identifier(text: &str) -> Option<String> {
    let (namespace, path) = text.split_once(':').unwrap_or(("minecraft", text));
    let valid = |s: &str, extra: &[char]| {
        s.chars()
            .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-') || extra.contains(&c))
    };
    (!namespace.is_empty()
        && !path.is_empty()
        && valid(namespace, &[])
        && valid(path, &['/']))
    .then(|| format!("{namespace}:{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_minecraft_namespace() {
        assert_eq!(parse_identifier("stone").as_deref(), Some("minecraft:stone"));
    }

    #[test]
    fn accepts_namespace_and_path() {
        assert_eq!(
            parse_identifier("mymod:blocks/foo").as_deref(),
            Some("mymod:blocks/foo")
        );
    }

    #[test]
    fn rejects_invalid_identifiers() {
        assert_eq!(parse_identifier("MyMod:foo"), None);
        assert_eq!(parse_identifier("mymod:"), None);
    }
}
