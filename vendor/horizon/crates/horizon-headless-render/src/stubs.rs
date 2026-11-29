//! Minimal stand-ins for renderer-only modules used by headless data modules.
#![allow(dead_code, non_camel_case_types)]
pub mod chat {
    #[derive(Clone, Copy)]
    pub struct ChatOptions;
    #[derive(Clone, Copy)]
    pub struct ChatQol;
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod controller_ui {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod crash {
    #[derive(Clone, Copy)]
    pub struct ModCall;
    #[derive(Clone, Copy)]
    pub struct ModGuard;
    #[derive(Clone, Copy)]
    pub struct Report;
    pub fn enter_native_mod() {}
    pub fn release_tag() {}
    pub fn set_detail() {}
    pub fn version() {}
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod gfx {
    pub const ADDITIVE_PARTICLE_OVERLAY: usize = 0;
    #[derive(Clone, Copy)]
    pub struct Cull;
    pub const ENERGY_SWIRL_OVERLAY: usize = 0;
    #[derive(Clone, Copy)]
    pub struct Frustum;
    #[derive(Clone, Copy)]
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
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub const TERRAIN_MODEL_SOLID_OVERLAY: usize = 0;
    pub const TERRAIN_MODEL_CUTOUT_OVERLAY: usize = 0;
    pub const TERRAIN_MODEL_CUTOUT_MIPPED_OVERLAY: usize = 0;
    pub fn mark_oit() {}
}
pub mod graphics {
    pub const FILE: usize = 0;
    #[derive(Clone, Copy)]
    pub struct Graphics;
    #[derive(Clone, Copy)]
    pub struct GraphicsApi;
    #[derive(Clone, Copy)]
    pub struct ParallelTickMode;
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub enum LeafCullingMode { None }
}
pub mod graphics_ui {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod hdr_calibration {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod hud {
    #[derive(Clone, Copy)]
    pub struct Blend;
    #[derive(Clone, Copy)]
    pub struct GuiScale;
    #[derive(Clone, Copy)]
    pub struct HudAtlas;
    #[derive(Clone, Copy)]
    pub struct HudBatch;
    #[derive(Clone, Copy)]
    pub struct HudVertex;
    pub const MAX_ATLAS_SIZE: usize = 0;
    pub const MOD_IMAGE_SPRITE: usize = 0;
    #[derive(Clone, Copy)]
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
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub struct TextureFlags;
    pub const PACK_ICON_SIZE: usize = 0;
    pub const PACK_ICON_SLOTS: usize = 0;
}
pub mod menu_blur {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod mod_pipelines {
    #[derive(Clone, Copy)]
    pub struct Pipelines;
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod options_ui {
    #[derive(Clone, Copy)]
    pub struct Event;
    #[derive(Clone, Copy)]
    pub struct OptionsUi;
    #[derive(Clone, Copy)]
    pub struct Page;
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod post_chain {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub struct Extras;
    pub struct InternalTarget;
}
pub mod preedit {
    pub fn report_caret() {}
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod screen_draw {
    #[derive(Clone, Copy)]
    pub struct RenderPhase;
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub struct Draw;
    pub struct Measure;
    pub struct TextField;
    pub struct Backdrop;
}
pub mod split_profiles {
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn blit() {}
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub fn button() {}
    pub fn sprite() {}
    pub const WHITE: usize = 0;
    pub fn label() {}
    pub fn text() {}
    pub fn tooltip() {}
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
}
pub mod ui {
    #[derive(Clone, Copy)]
    pub struct Caret;
    #[derive(Clone, Copy)]
    pub struct EditBox;
    #[derive(Clone, Copy)]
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
    pub fn inside() {}
    pub fn fill() {}
    pub const GRAY: usize = 0;
    pub fn string_widget() {}
    pub fn label_lines() {}
    pub const WHITE: usize = 0;
    pub fn centered_text() {}
    pub fn store() {}
    pub fn api_context() {}
    pub fn toggle() {}
    pub fn java_whitespace() {}
    pub fn scrolling_text() {}
    pub fn scrollbar_sprites() {}
    pub fn scrollbar_thumb() {}
}
