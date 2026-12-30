//! Icons exported from the design: 20 px, white strokes, tinted when drawn.

use eframe::egui::{Color32, Image, ImageSource, Pos2, Rect, Ui, Vec2, include_image};

pub const SIZE: f32 = 20.0;

macro_rules! icons {
    ($($name:ident => $file:literal),* $(,)?) => {
        $(pub const $name: ImageSource<'static> =
            include_image!(concat!("../assets/icons/", $file, ".svg"));)*
    };
}

icons! {
    DOWNLOAD => "download",
    FILM => "film",
    MAXIMIZE => "maximize",
    PAUSE => "pause",
    PLAY => "play",
    REDO => "redo",
    SCISSORS => "scissors",
    SKIP_BACK => "skip-back",
    SKIP_FORWARD => "skip-forward",
    UNDO => "undo",
    UPLOAD => "upload",
    VOLUME => "volume",
    ZOOM_IN => "zoom-in",
    ZOOM_OUT => "zoom-out",
}

pub const WORDMARK: ImageSource<'static> = include_image!("../assets/wordmark.svg");

pub fn paint(ui: &Ui, icon: ImageSource<'static>, center: Pos2, color: Color32) {
    let rect = Rect::from_center_size(center, Vec2::splat(SIZE));
    Image::new(icon).tint(color).paint_at(ui, rect);
}
