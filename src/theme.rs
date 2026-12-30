//! Colours, type and shape from the "00 · Design System" page of the design.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, Visuals,
};

pub const BACKGROUND: Color32 = Color32::from_rgb(0x51, 0x4A, 0x51);
pub const SURFACE: Color32 = Color32::from_rgb(0x43, 0x3D, 0x43);
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x5E, 0x56, 0x5E);
pub const TEXT: Color32 = Color32::from_rgb(0xF6, 0xF4, 0xF6);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0xCF, 0xC8, 0xCF);
pub const BORDER: Color32 = Color32::from_rgb(0x6B, 0x63, 0x6B);
pub const PRIMARY: Color32 = Color32::from_rgb(0x69, 0xA1, 0xE7);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(0x1C, 0x1A, 0x1C);
pub const DANGER: Color32 = Color32::from_rgb(0xF2, 0x47, 0x82);

pub const RADIUS_M: f32 = 8.0;
pub const RADIUS_L: f32 = 12.0;

/// The design's "Shadow/M".
pub const SHADOW_M: Shadow = Shadow {
    offset: [0, 4],
    blur: 10,
    spread: 0,
    color: Color32::from_black_alpha(20),
};

pub fn border() -> Stroke {
    Stroke::new(1.0, BORDER)
}

/// Text size of labels, tabs, timecodes and the ruler.
pub fn label_font() -> FontId {
    FontId::proportional(16.0)
}

/// Mixes a little white into `color`, for hovered controls.
pub fn hovered(color: Color32) -> Color32 {
    color.lerp_to_gamma(Color32::WHITE, 0.12)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    // egui's own fonts stay behind Inter as fallbacks.
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".to_owned());
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = border();
    visuals.selection.bg_fill = PRIMARY.gamma_multiply(0.5);
    visuals.selection.stroke = Stroke::new(1.0, TEXT);
    visuals.text_cursor.stroke = Stroke::new(1.5, PRIMARY);
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
}
