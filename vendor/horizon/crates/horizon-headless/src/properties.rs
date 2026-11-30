//! Live `server.properties` edits, copied from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:2465-2472`.
//!
//! Vanilla writes one key and preserves the rest of the file. The headless server uses the same
//! `horizon-server-files` implementation; no game state is involved.

use std::path::Path;

use horizon_server_files::properties::{ServerProperties, SystemEntropy};

/// `DedicatedServerSettings.update`: change one key and store the file. Missing/invalid files are
/// ignored exactly as in the dedicated server (the log reports them elsewhere).
pub fn store_property(path: &Path, key: &str, value: String) -> bool {
    let Ok(properties) = ServerProperties::from_file(path, &mut SystemEntropy::default()) else {
        return false;
    };
    let Ok(properties) = properties.update(key, value) else {
        return false;
    };
    properties.store(path).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_preserves_the_file_and_changes_one_key() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-headless-properties-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("server.properties");
        std::fs::write(&path, "motd=Old\nmax-players=20\nunknown.keep=yes\n").unwrap();
        assert!(store_property(&path, "motd", "New".to_owned()));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("motd=New"), "{text}");
        assert!(text.contains("max-players=20"), "{text}");
        assert!(text.contains("unknown.keep=yes"), "{text}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
