//! The dedicated console's own commands, ported from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:1878-2472` and `console_whitelist`.
//!
//! These are the commands `DedicatedServer.handleConsoleInputs` handles itself; everything else
//! goes to the game's dispatcher, which the headless engine supplies through [`ConsoleHost`].
//! Only vanilla list/config state is owned here. Kicks, saves and game commands are side effects
//! routed through the host, so this module needs no `Game`, LAN hub, window or renderer.

use std::{
    net::IpAddr,
    path::Path,
    sync::{Arc, Mutex},
};

use horizon_protocol::crypto::uuid_string;
use horizon_server_files::user_lists::{BanEntry, NameAndId, OpEntry, WhiteEntry};

use crate::{
    config,
    settings::{set_auto_save, set_using_whitelist},
    state::ServerState,
};

/// A player the host knows about, for `list` and `kick`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnlinePlayer {
    pub name: String,
    pub uuid: u128,
    pub address: IpAddr,
}

/// What the console needs from the running server. The headless engine implements it; tests use a
/// synthetic recorder. Defaults keep a command useful before networking is ported.
pub trait ConsoleHost {
    /// A line the source (the console or RCON) is told.
    fn console_reply(&mut self, line: &str);
    /// Disconnect a player with a translated reason.
    fn kick(&mut self, _uuid: u128, _reason: &str) {}
    /// Flush the world save; the reply reports success.
    fn save_all(&mut self) -> Result<(), String> {
        Ok(())
    }
    /// Push the operator list to online players.
    fn sync_ops(&mut self) {}
    /// Run a line through the game's dispatcher (the default branch of the match).
    fn dispatch_game_command(&mut self, _line: &str) {}
    /// Players currently online, with the addresses `ban-ip` checks.
    fn online_players(&self) -> Vec<OnlinePlayer> {
        Vec::new()
    }
    /// Whether this line came from RCON (which changes the `say` source name).
    fn is_rcon(&self) -> bool {
        false
    }
    /// Resolve a name to a player: the user cache first, then vanilla's offline UUID. The UUID is
    /// derived from the lowercase name, but the name shown in replies keeps the operator's spelling.
    fn resolve(&self, name: &str) -> NameAndId {
        config::cached_user_by_name(name).unwrap_or_else(|| {
            let mut user = NameAndId::offline(&name.to_ascii_lowercase());
            user.name = name.to_owned();
            user
        })
    }

    /// `max-players`, reported by `list`.
    fn max_players(&self) -> usize {
        20
    }
}

/// What the loop does after a console line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// `stop` was entered; the lifecycle shell should begin shutting down.
    Stop,
    /// The line needs the world/config path to persist a property edit.
    PropertyWritten,
}

/// One console line. `path` is the universe's `server.properties`, used by the live setters.
pub fn dispatch<H: ConsoleHost>(
    host: &mut H,
    state: &mut ServerState,
    path: &Path,
    line: &str,
) -> Outcome {
    let line = line.strip_prefix('/').unwrap_or(line);
    let mut words = line.split_whitespace();
    let Some(command) = words.next() else {
        return Outcome::Continue;
    };
    let rest: Vec<&str> = words.collect();
    match command {
        "stop" => {
            host.console_reply("Stopping the server");
            if let Ok(mut lists) = state.lists.lock() {
                lists.stop = true;
            }
            Outcome::Stop
        }
        "save-all" => {
            host.console_reply("Saving the game (this may take a moment!)");
            let saved = host.save_all();
            if let Err(error) = &saved {
                log::error!("{error}");
            }
            host.console_reply(if saved.is_ok() {
                "Saved the game"
            } else {
                "Failed to save the game"
            });
            Outcome::Continue
        }
        "save-off" => {
            let key = if set_auto_save(&state.lists, false) {
                "Automatic saving is now disabled"
            } else {
                "Automatic saving is already disabled"
            };
            host.console_reply(key);
            Outcome::Continue
        }
        "save-on" => {
            let key = if set_auto_save(&state.lists, true) {
                "Automatic saving is now enabled"
            } else {
                "Automatic saving is already enabled"
            };
            host.console_reply(key);
            Outcome::Continue
        }
        "list" => {
            let guests = host.online_players();
            let names: Vec<String> = if rest.first() == Some(&"uuids") {
                guests
                    .iter()
                    .map(|player| format!("{} ({})", player.name, uuid_string(player.uuid)))
                    .collect()
            } else {
                guests.iter().map(|player| player.name.clone()).collect()
            };
            host.console_reply(&format!(
                "There are {} of a max of {} players online: {}",
                guests.len(),
                host.max_players(),
                names.join(", ")
            ));
            Outcome::Continue
        }
        "op" | "deop" if !rest.is_empty() => {
            let user = host.resolve(rest[0]);
            let level = state.op_level;
            let known = state
                .lists
                .lock()
                .map(|lists| lists.ops.contains(&user))
                .unwrap_or(false);
            let changed = if command == "op" {
                if !known {
                    state
                        .lists
                        .lock()
                        .map(|mut lists| {
                            lists.ops.add(OpEntry {
                                user: user.clone(),
                                level,
                                bypasses_player_limit: false,
                            })
                        })
                        .unwrap_or(false)
                } else {
                    false
                }
            } else if known {
                state
                    .lists
                    .lock()
                    .map(|mut lists| lists.ops.remove(&user))
                    .unwrap_or(false)
            } else {
                false
            };
            host.console_reply(&match (command, changed) {
                ("op", true) => format!("Made {} a server operator", user.name),
                ("op", false) => format!("Could not make {} a server operator", user.name),
                (_, true) => format!("Made {} no longer a server operator", user.name),
                (_, false) => format!("{} was not a server operator", user.name),
            });
            host.sync_ops();
            Outcome::Continue
        }
        "whitelist" => whitelist(host, state, path, &rest),
        "ban" if !rest.is_empty() => {
            let user = host.resolve(rest[0]);
            let reason = (rest.len() > 1).then(|| rest[1..].join(" "));
            let added = state
                .lists
                .lock()
                .map(|mut lists| lists.ban(&user, reason.clone()))
                .unwrap_or(false);
            if added {
                host.console_reply(&format!(
                    "Banned {} from the server{}",
                    user.name,
                    reason.as_ref().map_or(String::new(), |r| format!(": {r}"))
                ));
                host.kick(user.id, "multiplayer.disconnect.banned");
            } else {
                host.console_reply(&format!("{} is already banned from the server", user.name));
            }
            Outcome::Continue
        }
        "ban-ip" if !rest.is_empty() => {
            let name = host.resolve(rest[0]);
            let ip = rest[0]
                .parse::<IpAddr>()
                .ok()
                .or_else(|| host.online_players().into_iter().find(|p| p.name == rest[0]).map(|p| p.address));
            let Some(ip) = ip else {
                host.console_reply("Invalid IP address or player name");
                return Outcome::Continue;
            };
            let reason = (rest.len() > 1).then(|| rest[1..].join(" "));
            let key = ip.to_string();
            let added = state
                .lists
                .lock()
                .map(|mut lists| lists.ban_ip(&key, reason.clone()))
                .unwrap_or(false);
            if !added {
                host.console_reply("That IP address is already banned from the server");
                return Outcome::Continue;
            }
            host.console_reply(&format!(
                "Banned {} from the server{}",
                ip,
                reason.as_ref().map_or(String::new(), |r| format!(": {r}"))
            ));
            for player in host.online_players() {
                if player.address == ip {
                    host.kick(player.uuid, "multiplayer.disconnect.ip_banned");
                }
            }
            let _ = name;
            Outcome::Continue
        }
        "pardon" if !rest.is_empty() => {
            let user = host.resolve(rest[0]);
            let removed = state
                .lists
                .lock()
                .map(|mut lists| lists.bans.remove(&user))
                .unwrap_or(false);
            host.console_reply(&if removed {
                format!("Pardoned {}", user.name)
            } else {
                format!("{} was not banned", user.name)
            });
            Outcome::Continue
        }
        "pardon-ip" if !rest.is_empty() => {
            let Ok(ip) = rest[0].parse::<IpAddr>() else {
                host.console_reply("Invalid IP address");
                return Outcome::Continue;
            };
            let key = ip.to_string();
            let removed = state
                .lists
                .lock()
                .map(|mut lists| lists.ip_bans.remove(&key))
                .unwrap_or(false);
            host.console_reply(&if removed {
                format!("Pardoned {ip}")
            } else {
                format!("{ip} was not banned")
            });
            Outcome::Continue
        }
        "banlist" => {
            let lists = state.lists.lock();
            let mut lines: Vec<String> = Vec::new();
            if let Ok(lists) = &lists {
                let which = rest.first().copied().unwrap_or("");
                if which != "ips" {
                    for entry in lists.bans.entries() {
                        lines.push(ban_line(&entry.user.name, &entry.source, &entry.reason));
                    }
                }
                if which != "players" {
                    for entry in lists.ip_bans.entries() {
                        lines.push(ban_line(&entry.user, &entry.source, &entry.reason));
                    }
                }
            }
            if lines.is_empty() {
                host.console_reply("There are no banned players or IP addresses");
            } else {
                host.console_reply(&format!("There are {} banned entries:", lines.len()));
                for line in lines {
                    host.console_reply(&line);
                }
            }
            Outcome::Continue
        }
        "kick" if !rest.is_empty() => {
            let Some(player) = host
                .online_players()
                .into_iter()
                .find(|p| p.name == rest[0] || uuid_string(p.uuid) == rest[0])
            else {
                host.console_reply("No player was found");
                return Outcome::Continue;
            };
            let reason = if rest.len() > 1 {
                rest[1..].join(" ")
            } else {
                "multiplayer.disconnect.kicked".to_owned()
            };
            host.kick(player.uuid, &reason);
            host.console_reply(&format!("Kicked {}", player.name));
            Outcome::Continue
        }
        "say" if !rest.is_empty() => {
            let message = rest.join(" ");
            let name = if host.is_rcon() { "Rcon" } else { "Server" };
            host.console_reply(&format!("[Not Secure] [{name}] {message}"));
            Outcome::Continue
        }
        "help" => {
            host.console_reply(
                "Available console commands: stop, save-all, save-on, save-off, list, op, deop, \
                 whitelist, ban, ban-ip, pardon, pardon-ip, banlist, kick, say, help",
            );
            Outcome::Continue
        }
        _ => {
            host.dispatch_game_command(line);
            Outcome::Continue
        }
    }
}

fn ban_line(name: &str, source: &str, reason: &Option<String>) -> String {
    format!(
        "{name} (source: {source}, reason: {})",
        reason.as_deref().unwrap_or("Banned by an operator.")
    )
}

/// The `whitelist` subcommands, from upstream `console_whitelist`.
fn whitelist<H: ConsoleHost>(
    host: &mut H,
    state: &mut ServerState,
    path: &Path,
    rest: &[&str],
) -> Outcome {
    match rest {
        ["on"] | ["off"] => {
            let on = rest[0] == "on";
            let (turned_on, reply) = {
                let lists = state.lists.lock();
                let current = lists.map(|l| l.use_whitelist).unwrap_or(false);
                (
                    on && !current,
                    match (on, current) {
                        (true, true) => "The whitelist is already enabled",
                        (true, false) => "The whitelist is now enabled",
                        (false, false) => "The whitelist is already disabled",
                        (false, true) => "The whitelist is now disabled",
                    },
                )
            };
            set_using_whitelist(&state.lists, path, on);
            host.console_reply(reply);
            if turned_on {
                host.sync_ops();
            }
            Outcome::PropertyWritten
        }
        ["list"] => {
            let names: Vec<String> = state
                .lists
                .lock()
                .map(|lists| {
                    lists
                        .white
                        .entries()
                        .iter()
                        .map(|entry| entry.user.name.clone())
                        .collect()
                })
                .unwrap_or_default();
            if names.is_empty() {
                host.console_reply("There are no whitelisted players");
            } else {
                host.console_reply(&format!(
                    "There are {} whitelisted players: {}",
                    names.len(),
                    names.join(", ")
                ));
            }
            Outcome::Continue
        }
        ["reload"] => {
            if let Ok(mut lists) = state.lists.lock() {
                let _ = lists.white.load();
            }
            host.console_reply("Reloaded the whitelist");
            host.sync_ops();
            Outcome::Continue
        }
        ["add", name] | ["remove", name] => {
            let user = host.resolve(name);
            let mut lists = state.lists.lock();
            let (ok, reply) = if let Ok(lists) = &mut lists {
                if rest[0] == "add" {
                    if lists.white.contains(&user) {
                        (false, format!("{} is already whitelisted", user.name))
                    } else {
                        lists.white.add(WhiteEntry { user: user.clone() });
                        (true, format!("Added {} to the whitelist", user.name))
                    }
                } else if lists.white.remove(&user) {
                    (true, format!("Removed {} from the whitelist", user.name))
                } else {
                    (false, format!("{} was not whitelisted", user.name))
                }
            } else {
                (false, "Could not change the whitelist".to_owned())
            };
            drop(lists);
            host.console_reply(&reply);
            if ok && rest[0] == "remove" {
                host.sync_ops();
            }
            Outcome::Continue
        }
        _ => {
            host.console_reply("Unknown whitelist argument");
            Outcome::Continue
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::Lists;
    use horizon_perf_format::v1::HorizonOptions;
    use std::sync::mpsc;

    #[derive(Default)]
    struct Recorder {
        replies: Vec<String>,
        kicked: Vec<(u128, String)>,
        dispatched: Vec<String>,
        saved: usize,
        synced: usize,
        players: Vec<OnlinePlayer>,
    }

    impl ConsoleHost for Recorder {
        fn console_reply(&mut self, line: &str) {
            self.replies.push(line.to_owned());
        }
        fn kick(&mut self, uuid: u128, reason: &str) {
            self.kicked.push((uuid, reason.to_owned()));
        }
        fn save_all(&mut self) -> Result<(), String> {
            self.saved += 1;
            Ok(())
        }
        fn sync_ops(&mut self) {
            self.synced += 1;
        }
        fn dispatch_game_command(&mut self, line: &str) {
            self.dispatched.push(line.to_owned());
        }
        fn online_players(&self) -> Vec<OnlinePlayer> {
            self.players.clone()
        }
    }

    fn scratch(name: &str) -> (std::path::PathBuf, ServerState, Recorder) {
        let dir = std::env::temp_dir().join(format!("hz-console-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("server.properties"), "max-players=20\n").unwrap();
        // The vanilla list files are loaded from the process cwd; the crate tests run isolated in
        // their own process, so a fresh Lists is enough for these synthetic cases.
        let lists = Arc::new(Mutex::new(Lists::load()));
        let (_tx, rx) = mpsc::channel();
        let state = ServerState::new(lists, rx, HorizonOptions::default());
        (dir, state, Recorder::default())
    }

    #[test]
    fn stop_sets_the_flag_and_stops() {
        let (dir, mut state, mut host) = scratch("stop");
        let outcome = dispatch(&mut host, &mut state, &dir.join("server.properties"), "stop");
        assert_eq!(outcome, Outcome::Stop);
        assert!(state.lists.lock().unwrap().stop);
        assert_eq!(host.replies.last().unwrap(), "Stopping the server");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn whitelist_add_remove_on_off_and_list() {
        let (dir, mut state, mut host) = scratch("whitelist");
        let path = dir.join("server.properties");
        dispatch(&mut host, &mut state, &path, "whitelist add Kim0");
        assert!(state.lists.lock().unwrap().white.entries().len() == 1);
        assert_eq!(host.replies.last().unwrap(), "Added Kim0 to the whitelist");
        dispatch(&mut host, &mut state, &path, "whitelist list");
        assert!(host.replies.last().unwrap().contains("Kim0"));
        dispatch(&mut host, &mut state, &path, "whitelist on");
        assert!(state.lists.lock().unwrap().use_whitelist);
        dispatch(&mut host, &mut state, &path, "whitelist off");
        assert!(!state.lists.lock().unwrap().use_whitelist);
        dispatch(&mut host, &mut state, &path, "whitelist remove Kim0");
        assert!(state.lists.lock().unwrap().white.entries().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn ban_pardon_ip_banlist_and_kick() {
        let (dir, mut state, mut host) = scratch("ban");
        let path = dir.join("server.properties");
        let uuid = 0x00000000_00000000_00000000_000000000001u128;
        host.players.push(OnlinePlayer {
            name: "Kim0".to_owned(),
            uuid,
            address: "127.0.0.1".parse().unwrap(),
        });
        host.players.push(OnlinePlayer {
            name: "IpGuest".to_owned(),
            uuid: 2,
            address: "10.0.0.9".parse().unwrap(),
        });
        dispatch(&mut host, &mut state, &path, "ban Kim0 greetings");
        assert!(state.lists.lock().unwrap().bans.entries().len() == 1);
        assert_eq!(host.kicked.len(), 1);
        dispatch(&mut host, &mut state, &path, "banlist");
        assert!(host.replies.iter().any(|r| r.contains("Kim0")));
        dispatch(&mut host, &mut state, &path, "pardon Kim0");
        assert!(state.lists.lock().unwrap().bans.entries().is_empty());
        dispatch(&mut host, &mut state, &path, "ban-ip 10.0.0.9");
        assert!(state.lists.lock().unwrap().ip_bans.entries().len() == 1);
        dispatch(&mut host, &mut state, &path, "pardon-ip 10.0.0.9");
        assert!(state.lists.lock().unwrap().ip_bans.entries().is_empty());
        dispatch(&mut host, &mut state, &path, "kick Kim0 bye");
        assert_eq!(host.kicked.len(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn save_toggles_and_list_and_unknown_go_to_the_game() {
        let (dir, mut state, mut host) = scratch("save");
        let path = dir.join("server.properties");
        dispatch(&mut host, &mut state, &path, "save-off");
        assert!(!state.lists.lock().unwrap().autosave);
        dispatch(&mut host, &mut state, &path, "save-on");
        assert!(state.lists.lock().unwrap().autosave);
        dispatch(&mut host, &mut state, &path, "save-all");
        assert_eq!(host.saved, 1);
        dispatch(&mut host, &mut state, &path, "list uuids");
        assert!(host.replies.last().unwrap().contains("of a max of 20"));
        dispatch(&mut host, &mut state, &path, "difficulty hard");
        assert_eq!(host.dispatched, vec!["difficulty hard".to_owned()]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
