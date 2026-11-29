//! Operator, whitelist and ban lists, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:544-740,833-878`.
//!
//! The data types come from `horizon-server-files`, which needs no window or renderer. Client-only
//! log-capture is replaced with the standard `log` facade.

use horizon_core::nbt::{JavaString, Tag};
use horizon_protocol::crypto::uuid_string;
use horizon_protocol::text::translatable;
use horizon_server_files::user_lists::{
    BanEntry, BanList, Change, IpBanList, NameAndId, OpList, WhiteList, format_date,
};

use crate::events;
use crate::whitelist::parse_whitelist_bypass;

/// The operator, whitelist and ban lists shared with connection threads.
pub struct Lists {
    pub ops: OpList,
    pub white: WhiteList,
    pub bans: BanList,
    pub ip_bans: IpBanList,
    pub use_whitelist: bool,
    pub enforce_whitelist: bool,
    pub op_level: i32,
    pub player_idle_timeout: i32,
    pub stop: bool,
    pub autosave: bool,
    pub whitelist_bypass: Vec<String>,
}

fn log(level: &str, message: &str) {
    match level {
        "WARN" => log::warn!("{message}"),
        "ERROR" => log::error!("{message}"),
        _ => log::info!("{message}"),
    }
}

fn listed<E>(list: &str, change: Change<E>) -> (String, E) {
    match change {
        Change::Added(e) => (format!("{list}_added"), e),
        Change::Removed(e) => (format!("{list}_removed"), e),
    }
}

fn ban_fields<T>(ban: &BanEntry<T>) -> serde_json::Value {
    serde_json::json!({ "reason": ban.reason, "source": ban.source, "expires": ban.expires })
}

fn ban_date(millis: i64) -> String {
    let s = format_date(millis);
    format!("{} at {} UTC", &s[..10], &s[11..19])
}

/// `PlayerList.canPlayerLogin`'s ban message.
pub fn ban_message(ban: &BanEntry<NameAndId>) -> Tag {
    let mut reason = translatable_tag(
        "multiplayer.disconnect.banned.reason",
        vec![ban_reason(&ban.reason)],
    );
    if let Some(expires) = ban.expires {
        append(
            &mut reason,
            translatable_tag(
                "multiplayer.disconnect.banned.expiration",
                vec![Tag::String(JavaString::from(ban_date(expires).as_str()))],
            ),
        );
    }
    reason
}

fn ban_reason(reason: &Option<String>) -> Tag {
    match reason {
        Some(r) => Tag::String(JavaString::from(r.as_str())),
        None => translatable("multiplayer.disconnect.banned.reason.default", &[]),
    }
}

fn translatable_tag(key: &str, args: Vec<Tag>) -> Tag {
    Tag::compound([
        ("translate", Tag::String(JavaString::from(key))),
        ("with", Tag::List(args)),
    ])
}

fn append(to: &mut Tag, sibling: Tag) {
    if let Tag::Compound(map) = to {
        let extra = map
            .entry(JavaString::from("extra"))
            .or_insert_with(|| Tag::List(Vec::new()));
        if let Tag::List(items) = extra {
            items.push(sibling);
        }
    }
}

impl Lists {
    /// Load the four vanilla JSON lists from the working directory and install event watchers.
    pub fn load() -> Self {
        let mut l = Self {
            ops: OpList::new("ops.json"),
            white: WhiteList::new("whitelist.json"),
            bans: BanList::new("banned-players.json"),
            ip_bans: IpBanList::new("banned-ips.json"),
            use_whitelist: false,
            enforce_whitelist: false,
            op_level: 4,
            player_idle_timeout: 0,
            stop: false,
            autosave: true,
            whitelist_bypass: Vec::new(),
        };
        if let Ok(text) = std::fs::read_to_string("whitelist-bypass.txt") {
            match parse_whitelist_bypass(&text) {
                Ok(prefixes) => {
                    log(
                        "INFO",
                        &format!(
                            "whitelist-bypass.txt: {} UUID prefix(es) skip the whitelist",
                            prefixes.len()
                        ),
                    );
                    l.whitelist_bypass = prefixes;
                }
                Err(e) => log("ERROR", &format!("{e}; the file is ignored")),
            }
        }
        l.ops.watch(|change| {
            let (kind, e) = listed("operators", change);
            events::record(
                &kind,
                &e.user.name,
                e.user.id,
                serde_json::json!({ "level": e.level, "bypassesPlayerLimit": e.bypasses_player_limit }),
            );
        });
        l.white.watch(|change| {
            let (kind, e) = listed("allowlist", change);
            events::record(&kind, &e.user.name, e.user.id, serde_json::json!({}));
        });
        l.bans.watch(|change| {
            let (kind, e) = listed("bans", change);
            events::record(&kind, &e.user.name, e.user.id, ban_fields(&e));
        });
        l.ip_bans.watch(|change| {
            let (kind, e) = listed("ip_bans", change);
            let mut fields = ban_fields(&e);
            fields["ip"] = e.user.clone().into();
            events::record_server(&kind, fields);
        });
        let warn = |what: &str, r: std::result::Result<(), String>| {
            if let Err(e) = r {
                log("WARN", &format!("Failed to {what}: {e}"));
            }
        };
        let saved = |r: std::io::Result<()>| r.map_err(|e| e.to_string());
        warn("load user banlist", l.bans.load());
        warn("save user banlist", saved(l.bans.save()));
        warn("load ip banlist", l.ip_bans.load());
        warn("save ip banlist", saved(l.ip_bans.save()));
        warn("load operators list", l.ops.load());
        warn("load white-list", l.white.load());
        warn("save operators list", saved(l.ops.save()));
        if !l.white.file.exists() {
            warn("save white-list", saved(l.white.save()));
        }
        l
    }

    /// `PlayerList.isWhiteListed`.
    pub fn whitelisted(&self, user: &NameAndId) -> bool {
        !self.use_whitelist
            || self.ops.contains(user)
            || self.white.contains(user)
            || self.bypasses_whitelist(user.id)
    }

    fn bypasses_whitelist(&self, id: u128) -> bool {
        let id = uuid_string(id);
        self.whitelist_bypass
            .iter()
            .any(|p| id.starts_with(p.as_str()))
    }

    /// The console's `/ban` of one player.
    pub fn ban(&mut self, user: &NameAndId, reason: Option<String>) -> bool {
        !self.bans.contains(user)
            && self.bans.add(BanEntry::new(
                user.clone(),
                Some("Server".into()),
                None,
                reason,
            ))
    }

    /// The console's `/ban-ip`.
    pub fn ban_ip(&mut self, ip: &str, reason: Option<String>) -> bool {
        let ip = ip.to_owned();
        !self.ip_bans.contains(&ip)
            && self
                .ip_bans
                .add(BanEntry::new(ip, Some("Server".into()), None, reason))
    }

    /// `PlayerList.canPlayerLogin`, before the player count check.
    pub fn can_login(
        &mut self,
        address: std::net::SocketAddr,
        user: &NameAndId,
    ) -> Option<Tag> {
        if self.bans.contains(user)
            && let Some(ban) = self.bans.get(user).cloned()
        {
            return Some(ban_message(&ban));
        }
        if !self.whitelisted(user) {
            return Some(translatable("multiplayer.disconnect.not_whitelisted", &[]));
        }
        let ip = address.ip().to_string();
        if self.ip_bans.contains(&ip)
            && let Some(ban) = self.ip_bans.get(&ip).cloned()
        {
            let mut reason = translatable_tag(
                "multiplayer.disconnect.banned_ip.reason",
                vec![ban_reason(&ban.reason)],
            );
            if let Some(expires) = ban.expires {
                append(
                    &mut reason,
                    translatable_tag(
                        "multiplayer.disconnect.banned_ip.expiration",
                        vec![Tag::String(JavaString::from(ban_date(expires).as_str()))],
                    ),
                );
            }
            return Some(reason);
        }
        None
    }
}
