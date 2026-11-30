//! Dedicated-server startup configuration, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/{mod.rs,biome_regions.rs,missing_mods.rs}`.
//!
//! Only the file/config and user-cache parts are copied. World opening (`choose`) stays in the
//! engine until the headless world lifecycle exists.

use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock},
    time::Instant,
};

use horizon_server_files::{
    biome_regions::{BiomeRegions as BiomeRegionsSettings, MissingRegions},
    properties::ServerProperties,
    user_cache::UserCache,
    user_lists::NameAndId,
};
use serde::Deserialize;

/// What startup read before resources were loaded.
#[derive(Debug)]
pub struct Setup {
    pub props: ServerProperties,
    pub universe: PathBuf,
    pub level_name: String,
    pub port: Option<u16>,
    pub started: Instant,
    /// `--allowMissingMods`: open a world whose saved mods are missing.
    pub allow_missing_mods: bool,
}

static SETUP: OnceLock<Mutex<Option<Setup>>> = OnceLock::new();
/// `usercache.json`, used by the server thread only.
static USER_CACHE: Mutex<Option<UserCache>> = Mutex::new(None);

/// Store the startup snapshot once.
pub fn set_setup(setup: Setup) {
    *SETUP.get_or_init(|| Mutex::new(None))
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(setup);
}

/// Read the startup snapshot.
pub fn setup() -> Option<std::sync::MutexGuard<'static, Option<Setup>>> {
    SETUP.get().map(|slot| slot.lock().unwrap_or_else(|e| e.into_inner()))
}

/// A player who joined is cached (and the file saved by `UserCache::add`).
pub fn player_joined(id: u128, name: &str) {
    if let Some(cache) = USER_CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        cache.add(NameAndId {
            id,
            name: name.to_owned(),
        });
    }
}

/// Install the user cache from `<universe>/usercache.json`.
pub fn set_user_cache(cache: UserCache) {
    *USER_CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(cache);
}

/// A cached player by id.
pub fn cached_user_by_id(id: u128) -> Option<NameAndId> {
    USER_CACHE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_mut()?
        .get_by_id(id)
}

/// A cached player by name (any case).
pub fn cached_user_by_name(name: &str) -> Option<NameAndId> {
    USER_CACHE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()?
        .find_by_name(name)
}

/// `server.toml`'s `[missing_mods]`.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissingModsSettings {
    #[serde(default)]
    pub allow: bool,
}

/// Parse the `[missing_mods]` section, defaulting to refusing to open a world with missing mods.
pub fn parse_missing_mods(text: &str) -> Result<MissingModsSettings, String> {
    let mut table = toml::from_str::<toml::Table>(text).map_err(|e| e.to_string())?;
    match table.remove("missing_mods") {
        Some(section) => section
            .try_into::<MissingModsSettings>()
            .map_err(|e| format!("[missing_mods]: {e}")),
        None => Ok(MissingModsSettings::default()),
    }
}

/// Whether `server.toml` allows opening a world with missing mods.
pub fn missing_mods_allowed(path: &std::path::Path) -> Result<bool, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(parse_missing_mods(&text)?.allow),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Parse the `[biome_regions]` section, defaulting to refusing missing mod regions.
pub fn parse_biome_regions(text: &str) -> Result<BiomeRegionsSettings, String> {
    let mut table = toml::from_str::<toml::Table>(text).map_err(|e| e.to_string())?;
    match table.remove("biome_regions") {
        Some(section) => section
            .try_into::<BiomeRegionsSettings>()
            .map_err(|e| format!("[biome_regions]: {e}")),
        None => Ok(BiomeRegionsSettings::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_mods_defaults_to_refuse() {
        assert_eq!(parse_missing_mods("").unwrap(), MissingModsSettings::default());
        assert_eq!(
            parse_missing_mods("[missing_mods]\nallow = true\n").unwrap(),
            MissingModsSettings { allow: true }
        );
        assert!(parse_missing_mods("[missing_mods]\nunknown = 1\n").is_err());
    }

    #[test]
    fn biome_regions_defaults_and_values() {
        let default = BiomeRegionsSettings {
            missing: MissingRegions::Refuse,
            adopt_installed: false,
        };
        assert_eq!(parse_biome_regions("").unwrap(), default);
        assert_eq!(
            parse_biome_regions("[biome_regions]\nmissing = \"vanilla\"\nadopt_installed = true\n")
                .unwrap(),
            BiomeRegionsSettings {
                missing: MissingRegions::Vanilla,
                adopt_installed: true,
            }
        );
        assert!(parse_biome_regions("[biome_regions]\nmissing = \"skip\"\n").is_err());
    }
}
