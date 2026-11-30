//! Server watchdog, adapted from upstream
//! `horizon-client/src/game/interface/dedicated/mod.rs:51-156`.
//!
//! The timing and stop semantics are preserved. Crash-report writing is injected as a callback so
//! the headless crate does not need the client renderer or its crash-report machinery.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::time::{Duration, Instant};

use horizon_threads::stack_dump::Watched;

/// Handler called when a tick exceeds `max_tick_time`. The callback receives the log message and
/// the captured server-thread stack; returning true means a crash report was written.
pub type CrashHandler = dyn Fn(&str, String) -> bool + Send + Sync;

/// What the tick loop tells the watchdog: when the current tick was due, how long a tick is, and
/// whether the server is still running.
pub struct Watchdog {
    server: Watched,
    base: Instant,
    next_nanos: AtomicU64,
    tick_nanos: AtomicU64,
    running: AtomicBool,
    handler: Box<CrashHandler>,
}

/// Stops monitoring on every exit from the tick loop, including an error or panic.
pub struct StopWatchdog(Option<Arc<Watchdog>>);

impl Drop for StopWatchdog {
    fn drop(&mut self) {
        if let Some(watchdog) = &self.0 {
            watchdog.running.store(false, Ordering::Relaxed);
        }
    }
}

impl Watchdog {
    /// Start a watchdog thread for `max_tick_time` milliseconds (none when <= 0).
    pub fn start(max_tick_time: i64, handler: Box<CrashHandler>) -> Option<Arc<Self>> {
        let max = Duration::from_millis(u64::try_from(max_tick_time).ok().filter(|m| *m > 0)?);
        let watchdog = Arc::new(Self {
            server: Watched::current(),
            base: Instant::now(),
            next_nanos: AtomicU64::new(0),
            tick_nanos: AtomicU64::new(50_000_000),
            running: AtomicBool::new(true),
            handler,
        });
        let shared = watchdog.clone();
        std::thread::Builder::new()
            .name("Server Watchdog".into())
            .spawn(move || shared.run(max))
            .ok()?;
        Some(watchdog)
    }

    /// The tick loop is about to run the tick due at `next`.
    pub fn tick_due(&self, next: Instant, tick: Duration) {
        let nanos = next.saturating_duration_since(self.base).as_nanos();
        self.next_nanos
            .store(u64::try_from(nanos).unwrap_or(u64::MAX), Ordering::Relaxed);
        let tick = u64::try_from(tick.as_nanos()).unwrap_or(u64::MAX);
        self.tick_nanos.store(tick, Ordering::Relaxed);
    }

    /// How far behind the next due tick the loop currently is, in nanoseconds.
    pub fn behind_nanos(&self) -> u64 {
        let next = self.next_nanos.load(Ordering::Relaxed);
        // The first tick has not been announced yet, so there is no deadline to be behind.
        if next == 0 {
            return 0;
        }
        let now = u64::try_from(self.base.elapsed().as_nanos()).unwrap_or(u64::MAX);
        now.saturating_sub(next)
    }

    /// Stop the watchdog thread.
    pub fn stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    fn run(&self, max: Duration) {
        let max = u64::try_from(max.as_nanos()).unwrap_or(u64::MAX);
        while self.running.load(Ordering::Relaxed) {
            let behind = self.behind_nanos();
            if behind > max {
                let stack = self
                    .server
                    .stack(Duration::from_secs(5))
                    .unwrap_or_else(|_| "stack unavailable".to_owned());
                let took = behind as f64 / 1e9;
                let should = self.tick_nanos.load(Ordering::Relaxed) as f64 / 1e9;
                let message = format!(
                    "ServerWatchdog detected that a single server tick took {took:.2} seconds (should be max {should:.2})"
                );
                let written = (self.handler)(&message, stack);
                log::error!("{message}");
                if !written {
                    log::error!("We were unable to save this crash report to disk.");
                }
                std::process::exit(1);
            }
            let next = self.next_nanos.load(Ordering::Relaxed);
            let now = u64::try_from(self.base.elapsed().as_nanos()).unwrap_or(u64::MAX);
            let wait = (next + max).saturating_sub(now).max(1_000_000);
            std::thread::sleep(Duration::from_nanos(wait));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behind_is_zero_before_a_due_tick() {
        let watchdog = Watchdog {
            server: Watched::current(),
            base: Instant::now(),
            next_nanos: AtomicU64::new(0),
            tick_nanos: AtomicU64::new(50_000_000),
            running: AtomicBool::new(true),
            handler: Box::new(|_, _| false),
        };
        assert_eq!(watchdog.behind_nanos(), 0);
        watchdog.stop();
    }
}
