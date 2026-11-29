//! Headless replacements for renderer modules that contain only data/utility code.
//!
//! The full renderer is intentionally absent from `engine-headless` builds. These two modules are
//! used by the logical (server-side) gameplay crates, contain no graphics types, and are kept in
//! sync with their upstream sources by `include!` so there is only one copy of the code.

/// Fx hasher for hot maps keyed by small integers.
pub mod fast_hash {
    include!("../../horizon-client-render/src/fast_hash.rs");
}

/// Vanilla's unseeded randoms (sounds, screens, entity randoms).
pub mod random_source {
    include!("../../horizon-client-render/src/random_source.rs");
}
