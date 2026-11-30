//! Portable parts of the dedicated `server-status` control response, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/status.rs`.
//!
//! The LAN hub's player list is supplied by the caller; no `Game`, `LanHost` or render type is used.

use serde_json::{Value, json};
use std::time::{Duration, Instant};

use crate::state::ServerState;

/// The window the tick rate is measured over.
pub const TPS_WINDOW: Duration = Duration::from_secs(5);

/// A player entry in the status response.
#[derive(Clone, Debug)]
pub struct PlayerStatus {
    pub name: String,
    pub uuid: String,
    pub address: String,
    pub latency_ms: i64,
    pub dimension: String,
    pub position: [f64; 3],
}

impl PlayerStatus {
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "uuid": self.uuid,
            "address": self.address,
            "latency": self.latency_ms,
            "dimension": self.dimension,
            "position": self.position,
        })
    }
}

/// One level entry in the status response.
#[derive(Clone, Debug)]
pub struct LevelStatus {
    pub dimension: String,
    pub chunks: usize,
    pub entities: usize,
}

impl LevelStatus {
    pub fn to_json(&self) -> Value {
        json!({
            "dimension": self.dimension,
            "chunks": self.chunks,
            "entities": self.entities,
        })
    }
}

/// Tick timings and level/player data needed for `server-status`.
pub struct StatusInput {
    pub sorted_tick_nanos: Vec<u64>,
    pub target_tps: f64,
    pub levels: Vec<LevelStatus>,
    pub players: Vec<PlayerStatus>,
    pub max_players: usize,
    pub paused: bool,
}

/// Percentile of sorted tick samples, converted to milliseconds.
fn percentile(samples: &[u64], q: f64) -> f64 {
    let i = ((samples.len() as f64 * q) as usize).min(samples.len().saturating_sub(1));
    samples
        .get(i)
        .copied()
        .map_or(0.0, |nanos| nanos as f64 / 1e6)
}

/// Assemble the portable part of `server-status`.
pub fn server_status(state: &ServerState, input: &StatusInput) -> Value {
    let mspt = |q: f64| percentile(&input.sorted_tick_nanos, q);
    json!({
        "tps": state.tps(),
        "target_tps": input.target_tps,
        "mspt": {
            "average": input.sorted_tick_nanos.iter().sum::<u64>() as f64
                / input.sorted_tick_nanos.len().max(1) as f64 / 1e6,
            "p50": mspt(0.5),
            "p95": mspt(0.95),
            "p99": mspt(0.99),
        },
        "players": input.players.iter().map(PlayerStatus::to_json).collect::<Vec<_>>(),
        "max_players": input.max_players,
        "levels": input.levels.iter().map(LevelStatus::to_json).collect::<Vec<_>>(),
        "paused": input.paused,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lists::Lists, state::ServerState};
    use horizon_perf_format::v1::HorizonOptions;
    use std::sync::{Arc, Mutex};

    #[test]
    fn status_reports_tps_percentiles_and_levels() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let mut state = ServerState::new(
            Arc::new(Mutex::new(Lists::load())),
            rx,
            HorizonOptions::default(),
        );
        let now = Instant::now();
        for i in 0..11 {
            state.record_tick(now);
            let _ = i;
        }
        let input = StatusInput {
            sorted_tick_nanos: vec![40_000_000, 50_000_000, 60_000_000, 70_000_000, 80_000_000],
            target_tps: 20.0,
            levels: vec![LevelStatus {
                dimension: "minecraft:overworld".to_owned(),
                chunks: 289,
                entities: 7,
            }],
            players: vec![PlayerStatus {
                name: "Kim0".to_owned(),
                uuid: "00000000-0000-0000-0000-000000000001".to_owned(),
                address: "127.0.0.1".to_owned(),
                latency_ms: 12,
                dimension: "minecraft:overworld".to_owned(),
                position: [1.0, 64.0, 2.0],
            }],
            max_players: 20,
            paused: false,
        };
        let value = server_status(&state, &input);
        assert_eq!(value["target_tps"], 20.0);
        assert_eq!(value["mspt"]["p50"], 60.0);
        assert_eq!(value["levels"][0]["chunks"], 289);
        assert_eq!(value["players"][0]["name"], "Kim0");
        assert_eq!(value["max_players"], 20);
    }
}
