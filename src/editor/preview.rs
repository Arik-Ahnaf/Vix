use eframe::egui::{
    Align2, Color32, ColorImage, Context, Rect, Stroke, StrokeKind, TextureHandle, TextureOptions,
    Ui, epaint::RectShape, pos2, vec2,
};

use super::{Editor, MARGIN};
use crate::{icons, theme, timecode, widgets};

const ASPECT: f32 = 16.0 / 9.0;
const PLAYBACK_BAR_HEIGHT: f32 = 48.0;
/// Below this the playback controls would run into each other.
const PLAYBACK_BAR_MIN_WIDTH: f32 = 480.0;
/// Everything above and below the video, as spaced in the design.
const VERTICAL_SPACE: f32 = 130.0;
/// Room kept on both sides of the video so it never slides under the tool rail.
const SIDE_SPACE: f32 = 130.0;

impl Editor {
    pub(super) fn preview(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();

        let height = (area.height() - VERTICAL_SPACE)
            .min((area.width() - SIDE_SPACE * 2.0) / ASPECT)
            .max(0.0);
        let video = Rect::from_min_size(
            pos2(area.center().x - height * ASPECT / 2.0, area.top() + MARGIN),
            vec2(height * ASPECT, height),
        );
        let painter = ui.painter();
        painter.add(theme::SHADOW_M.as_shape(video, theme::RADIUS_L));
        painter.add(
            RectShape::filled(video, theme::RADIUS_L, Color32::WHITE).with_texture(
                self.sample_frame.id(),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            ),
        );

        let bar = Rect::from_min_size(
            pos2(
                area.center().x - video.width().max(PLAYBACK_BAR_MIN_WIDTH) / 2.0,
                video.bottom() + 16.0,
            ),
            vec2(
                video.width().max(PLAYBACK_BAR_MIN_WIDTH),
                PLAYBACK_BAR_HEIGHT,
            ),
        );
        self.playback_bar(ui, bar);
        self.tool_rail(ui, area);
    }

    fn playback_bar(&mut self, ui: &Ui, bar: Rect) {
        let middle = bar.center().y;
        let time = ui.painter().text(
            pos2(bar.left(), middle),
            Align2::LEFT_CENTER,
            timecode::precise(self.playhead),
            theme::label_font(),
            theme::TEXT,
        );
        ui.painter().text(
            pos2(time.right() + 8.0, middle),
            Align2::LEFT_CENTER,
            format!("/ {}", timecode::precise(self.clip.duration)),
            theme::label_font(),
            theme::TEXT_MUTED,
        );

        let center = bar.center();
        let side = vec2(52.0, 0.0);
        if widgets::icon_button(
            ui,
            center - side,
            icons::SKIP_BACK,
            "Go to start",
            theme::TEXT,
        )
        .clicked()
        {
            self.seek(0.0);
        }
        let (icon, name) = if self.playing {
            (icons::PAUSE, "Pause")
        } else {
            (icons::PLAY, "Play")
        };
        if widgets::play_button(ui, center, icon, name).clicked() {
            self.toggle_playing();
        }
        if widgets::icon_button(
            ui,
            center + side,
            icons::SKIP_FORWARD,
            "Go to end",
            theme::TEXT,
        )
        .clicked()
        {
            self.seek(self.clip.duration);
        }

        // Full screen does nothing until there is a video to show.
        let maximize = pos2(bar.right() - widgets::ICON_BUTTON / 2.0, middle);
        widgets::icon_button(ui, maximize, icons::MAXIMIZE, "Full screen", theme::TEXT);
        let name = if self.muted { "Unmute" } else { "Mute" };
        let volume = maximize - vec2(widgets::ICON_BUTTON, 0.0);
        if widgets::icon_button(ui, volume, icons::VOLUME, name, theme::TEXT).clicked() {
            self.muted = !self.muted;
        }
        if self.muted {
            let slash = [volume - vec2(8.0, 8.0), volume + vec2(8.0, 8.0)];
            ui.painter()
                .line_segment(slash, Stroke::new(1.5, theme::DANGER));
        }
    }

    fn tool_rail(&mut self, ui: &Ui, area: Rect) {
        let rail = Rect::from_min_size(area.min + vec2(MARGIN, MARGIN), vec2(82.0, 78.0));
        let painter = ui.painter();
        painter.add(theme::SHADOW_M.as_shape(rail, theme::RADIUS_L));
        painter.rect(
            rail,
            theme::RADIUS_L,
            theme::SURFACE,
            theme::border(),
            StrokeKind::Inside,
        );
        if widgets::tool_button(ui, rail.shrink(9.0), icons::SCISSORS, "Razor", self.razor)
            .clicked()
        {
            self.razor = !self.razor;
        }
    }
}

/// The sunset from the design, as a one pixel wide picture.
pub(super) fn sample_frame(ctx: &Context) -> TextureHandle {
    const HEIGHT: usize = 512;
    const TOP: Color32 = Color32::from_rgb(0x2B, 0x3A, 0x67);
    const MIDDLE: Color32 = Color32::from_rgb(0xC8, 0x6B, 0x85);
    const BOTTOM: Color32 = Color32::from_rgb(0xF3, 0xB2, 0x7A);
    const MIDDLE_AT: f32 = 0.55;

    let pixels = (0..HEIGHT)
        .map(|y| {
            let t = y as f32 / (HEIGHT - 1) as f32;
            if t < MIDDLE_AT {
                TOP.lerp_to_gamma(MIDDLE, t / MIDDLE_AT)
            } else {
                MIDDLE.lerp_to_gamma(BOTTOM, (t - MIDDLE_AT) / (1.0 - MIDDLE_AT))
            }
        })
        .collect();
    ctx.load_texture(
        "sample frame",
        ColorImage::new([1, HEIGHT], pixels),
        TextureOptions::LINEAR,
    )
}
