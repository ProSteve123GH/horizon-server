//! Minimal stand-ins for renderer-only modules used by headless data modules.
#![allow(dead_code, non_camel_case_types)]
pub mod chat {
    pub struct ChatOptions;
    pub struct ChatQol;
}
pub mod controller_ui {
}
pub mod crash {
    pub struct ModCall;
    pub struct ModGuard;
    pub struct Report;
    pub fn enter_native_mod() {}
    pub fn release_tag() {}
    pub fn set_detail() {}
    pub fn version() {}
}
pub mod gfx {
    pub const ADDITIVE_PARTICLE_OVERLAY: usize = 0;
    pub struct Cull;
    pub const ENERGY_SWIRL_OVERLAY: usize = 0;
    pub struct Frustum;
    pub struct JoinedFrusta;
    pub const OIT_ENTITY: usize = 0;
    pub const SHADOW_OVERLAY: usize = 0;
    pub const SPRITE_ARRAYS: usize = 0;
    pub const TRANSLUCENT_GLINT_ITEM_OVERLAY: usize = 0;
    pub const TRANSLUCENT_ITEM_OVERLAY: usize = 0;
    pub const TRANSLUCENT_PARTICLE_OVERLAY: usize = 0;
    pub fn adapter() {}
    pub fn entity_skin() {}
    pub fn mod_pipelines() {}
    pub fn pack_timing() {}
    pub fn sprite_split() {}
    pub fn world_primitives() {}
}
pub mod graphics {
    pub const FILE: usize = 0;
    pub struct Graphics;
    pub struct GraphicsApi;
    pub struct ParallelTickMode;
}
pub mod graphics_ui {
}
pub mod hdr_calibration {
}
pub mod hud {
    pub struct Blend;
    pub struct GuiScale;
    pub struct HudAtlas;
    pub struct HudBatch;
    pub struct HudVertex;
    pub const MAX_ATLAS_SIZE: usize = 0;
    pub const MOD_IMAGE_SPRITE: usize = 0;
    pub struct Rect;
    pub const TRIM_SLOTS: usize = 0;
    pub const WORLD_ICON_SLOTS: usize = 0;
    pub fn cit_glint() {}
    pub fn claimed_size_png() {}
    pub fn decode() {}
    pub fn decode_bytes() {}
    pub fn decode_image_bytes() {}
    pub fn grey_png() {}
    pub fn read_png() {}
    pub fn rgba() {}
    pub fn sprite_modifiers() {}
}
pub mod menu_blur {
}
pub mod mod_pipelines {
    pub struct Pipelines;
}
pub mod options_ui {
    pub struct Event;
    pub struct OptionsUi;
    pub struct Page;
}
pub mod post_chain {
}
pub mod preedit {
    pub fn report_caret() {}
}
pub mod screen_draw {
    pub struct RenderPhase;
}
pub mod split_profiles {
}
pub mod ui {
    pub struct Caret;
    pub struct EditBox;
    pub struct Scroll;
    pub fn action_button() {}
    pub fn blit_sprite() {}
    pub fn button() {}
    pub fn frame_button() {}
    pub fn hovered() {}
    pub fn list_background() {}
    pub fn menu_background() {}
    pub fn menu_tab_label() {}
    pub fn nine_slice() {}
    pub fn scrollbar() {}
    pub fn scrolling_text_around_at() {}
    pub fn separators() {}
    pub fn slider() {}
    pub fn slider_value() {}
    pub fn tiled() {}
    pub fn tiled_sized() {}
    pub fn tooltip() {}
    pub fn tooltip_menu() {}
}
