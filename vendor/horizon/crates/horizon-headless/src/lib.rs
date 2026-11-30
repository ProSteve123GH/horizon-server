//! Standalone server-side state and helpers for the headless dedicated server.
//!
//! Nothing here depends on `horizon-client`, `horizon-client-lib`, `horizon-client-render` or any
//! graphics/window/audio crate. The code is adapted from the pinned upstream dedicated server so
//! the existing desktop/Android client remains untouched.

pub mod config;
pub mod console;
pub mod entry;
pub mod events;
pub mod hooks;
pub mod identifier;
pub mod lists;
pub mod properties;
pub mod settings;
pub mod state;
pub mod status;
pub mod watchdog;
pub mod whitelist;
