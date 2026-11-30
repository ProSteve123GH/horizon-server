//! Live dedicated-server property setters, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:2410-2472` and `management.rs`.
//!
//! The network/hub side effects stay with the engine; this module owns the vanilla file/state
//! updates and their validation, with no `Game` or renderer dependency.

use std::{
    path::Path,
    sync::{Arc, Mutex},
};

use crate::{lists::Lists, properties::store_property, state::ServerState};

/// `DedicatedServer.setMaxPlayers`: the live limit and `max-players` in server.properties.
pub fn set_max_players(
    state: &mut ServerState,
    path: &Path,
    max_players: usize,
) {
    state.max_players = max_players;
    store_property(path, "max-players", max_players.to_string());
}

/// `DedicatedServer.setPlayerIdleTimeout`: the live timeout and its property.
pub fn set_player_idle_timeout(
    lists: &Arc<Mutex<Lists>>,
    path: &Path,
    minutes: i32,
) {
    if let Ok(mut lists) = lists.lock() {
        lists.player_idle_timeout = minutes;
    }
    store_property(path, "player-idle-timeout", minutes.to_string());
}

/// `DedicatedServer.setPauseWhenEmptySeconds`: the live timer and its property.
pub fn set_pause_when_empty_seconds(
    state: &mut ServerState,
    path: &Path,
    seconds: i32,
) {
    state.pause_when_empty_seconds = seconds;
    store_property(path, "pause-when-empty-seconds", seconds.to_string());
}

/// `DedicatedServer.setEnforceWhitelist`: the flag and its property.
pub fn set_enforce_whitelist(
    lists: &Arc<Mutex<Lists>>,
    path: &Path,
    on: bool,
) {
    if let Ok(mut lists) = lists.lock() {
        lists.enforce_whitelist = on;
    }
    store_property(path, "enforce-whitelist", on.to_string());
}

/// `DedicatedServer.setUsingWhitelist`: the flag and the `white-list` property.
pub fn set_using_whitelist(
    lists: &Arc<Mutex<Lists>>,
    path: &Path,
    on: bool,
) {
    if let Ok(mut lists) = lists.lock() {
        lists.use_whitelist = on;
    }
    store_property(path, "white-list", on.to_string());
}

/// `MinecraftServer.setAutoSave`: returns true when the flag actually changed, which is what the
/// `save-on` and `save-off` replies report.
pub fn set_auto_save(lists: &Arc<Mutex<Lists>>, enabled: bool) -> bool {
    if let Ok(mut lists) = lists.lock() {
        let changed = lists.autosave != enabled;
        lists.autosave = enabled;
        changed
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_perf_format::v1::HorizonOptions;

    fn scratch() -> (std::path::PathBuf, Arc<Mutex<Lists>>, std::sync::mpsc::Receiver<String>) {
        let dir = std::env::temp_dir().join(format!("horizon-headless-settings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("server.properties"),
            "max-players=20\nwhite-list=true\n",
        )
        .unwrap();
        let (_tx, rx) = std::sync::mpsc::channel();
        (dir, Arc::new(Mutex::new(Lists::load())), rx)
    }

    #[test]
    fn setters_update_live_state_and_properties() {
        let (dir, lists, rx) = scratch();
        let path = dir.join("server.properties");
        let mut state = ServerState::new(lists.clone(), rx, HorizonOptions::default());
        set_max_players(&mut state, &path, 12);
        set_player_idle_timeout(&lists, &path, 5);
        set_pause_when_empty_seconds(&mut state, &path, 3);
        set_enforce_whitelist(&lists, &path, true);
        set_using_whitelist(&lists, &path, false);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("max-players=12"), "{text}");
        assert!(text.contains("player-idle-timeout=5"), "{text}");
        assert!(text.contains("pause-when-empty-seconds=3"), "{text}");
        assert_eq!(state.max_players, 12);
        assert_eq!(state.pause_when_empty_seconds, 3);
        let lists = lists.lock().unwrap();
        assert_eq!(lists.player_idle_timeout, 5);
        assert!(lists.enforce_whitelist);
        assert!(!lists.use_whitelist);
        drop(lists);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
