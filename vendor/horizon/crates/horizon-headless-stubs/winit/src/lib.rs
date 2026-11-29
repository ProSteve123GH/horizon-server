//! Compile-only stand-in for `winit`; no window or event loop is created in headless builds.
pub mod keyboard { #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct KeyCode; }
pub mod event { #[derive(Clone, Copy, Default)] pub struct ModifiersState; }
pub mod dpi { #[derive(Clone, Copy)] pub struct PhysicalPosition<T>(pub T); }
pub mod window { #[derive(Clone, Copy)] pub enum CursorIcon { Default } }
