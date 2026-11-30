//! The state the dedicated loop keeps between ticks, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:881-919` and `report.rs:66-126`.
//!
//! `server_perf::ServerPerf` is deliberately replaced by a no-op trait: the real implementation
//! depends on `crate::gfx` and would pull the renderer into a headless build. Performance capture is
//! a later, separately validated step (HEADLESS_ARCHITECTURE.md, step 5).

use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use horizon_perf_format::v1::HorizonOptions;

use crate::lists::Lists;

/// What a perf sink needs from the server loop. The headless default is a no-op.
pub trait PerfSink: Send {
    fn tick(&mut self) {}
    fn status(&self) -> String {
        String::new()
    }
}

/// Built-in sink for servers that do not record a performance capture.
#[derive(Default)]
pub struct NoPerf;
impl PerfSink for NoPerf {}

/// A report being recorded (timing only; the client's span hooks are absent).
pub struct Recording {
    seconds: u32,
    started: Instant,
    ticks: u64,
    sampled_ticks: u64,
}

impl Recording {
    pub fn start(seconds: u32) -> Self {
        Self {
            seconds,
            started: Instant::now(),
            ticks: 0,
            sampled_ticks: 0,
        }
    }

    pub fn sample_next(&self) -> bool {
        self.ticks.is_multiple_of(20)
    }

    pub fn add(&mut self, sampled: bool) {
        self.ticks += 1;
        self.sampled_ticks += u64::from(sampled);
    }

    pub fn done(&self) -> bool {
        self.started.elapsed() >= Duration::from_secs(u64::from(self.seconds))
    }

    pub fn status(&self) -> String {
        format!(
            "Recording a performance report: {} of {} s, {} ticks",
            self.started.elapsed().as_secs(),
            self.seconds,
            self.ticks
        )
    }
}

/// The state the dedicated loop keeps between ticks.
pub struct ServerState {
    pub lists: Arc<Mutex<Lists>>,
    pub console: std::sync::mpsc::Receiver<String>,
    pub empty_ticks: i32,
    pub empty_since: Option<Instant>,
    pub given_back: usize,
    pub pause_when_empty_seconds: i32,
    pub ticks: VecDeque<Instant>,
    pub paused: bool,
    pub broadcast_console: bool,
    pub broadcast_rcon: bool,
    pub op_level: i32,
    pub report: Option<Recording>,
    pub memory_due: Option<(f64, u32)>,
    pub perf: Box<dyn PerfSink>,
    pub perf_epoch: Instant,
    pub horizon: HorizonOptions,
    pub view: (u32, u32),
    pub max_players: usize,
    pub compression: i32,
    pub game_mode: i32,
    pub force_game_mode: bool,
}

impl ServerState {
    pub fn new(
        lists: Arc<Mutex<Lists>>,
        console: std::sync::mpsc::Receiver<String>,
        horizon: HorizonOptions,
    ) -> Self {
        Self {
            lists,
            console,
            empty_ticks: 0,
            empty_since: None,
            given_back: 0,
            pause_when_empty_seconds: 0,
            ticks: VecDeque::new(),
            paused: false,
            broadcast_console: true,
            broadcast_rcon: true,
            op_level: 4,
            report: None,
            memory_due: None,
            perf: Box::new(NoPerf),
            perf_epoch: Instant::now(),
            horizon,
            view: (10, 10),
            max_players: 20,
            compression: 256,
            game_mode: 0,
            force_game_mode: false,
        }
    }

    /// Ticks per second over the last few seconds.
    pub fn tps(&self) -> f64 {
        match (self.ticks.front(), self.ticks.back()) {
            (Some(first), Some(last)) if self.ticks.len() > 1 => {
                (self.ticks.len() - 1) as f64 / last.duration_since(*first).as_secs_f64().max(1e-9)
            }
            _ => 0.0,
        }
    }

    /// Record one tick in the rate history, keeping the last 100 instants.
    pub fn record_tick(&mut self, now: Instant) {
        self.ticks.push_back(now);
        if self.ticks.len() > 100 {
            self.ticks.pop_front();
        }
        self.perf.tick();
        if let Some(report) = &mut self.report {
            report.add(report.sample_next());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_history_is_bounded() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let lists = Arc::new(Mutex::new(Lists::load()));
        let mut state = ServerState::new(lists, rx, HorizonOptions::default());
        for _ in 0..150 {
            state.record_tick(Instant::now());
        }
        assert_eq!(state.ticks.len(), 100);
        assert_eq!(state.perf.status(), "");
    }
}
