use eframe::egui::{
    Align2, CornerRadius, Frame, Id, Key, Margin, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit,
    Ui, epaint::RectShape, pos2, vec2,
};

use super::{Editor, MARGIN};
use crate::{icons, theme, timecode, widgets};

/// Length of the timeline when fully zoomed out, in seconds.
const TIMELINE_LENGTH: f64 = 30.0;
const MAX_ZOOM: f64 = 16.0;
/// Smallest distance between two ruler labels, in points.
const MIN_LABEL_GAP: f32 = 110.0;
const HANDLE_WIDTH: f32 = 12.0;

/// The part of the timeline that is on screen.
pub(super) struct View {
    /// 1 shows the whole timeline, 2 half of it, and so on.
    zoom: f64,
    /// Time at the left edge, in seconds.
    start: f64,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            start: 0.0,
        }
    }
}

impl View {
    /// Seconds on screen.
    fn length(&self) -> f64 {
        TIMELINE_LENGTH / self.zoom
    }

    fn scroll_to(&mut self, start: f64) {
        self.start = start.clamp(0.0, TIMELINE_LENGTH - self.length());
    }

    /// Changes the zoom, keeping `anchor` where it is on screen. An anchor
    /// that is off screen moves to the middle.
    fn zoom_by(&mut self, factor: f64, anchor: f64) {
        let place = (anchor - self.start) / self.length();
        let place = if (0.0..=1.0).contains(&place) {
            place
        } else {
            0.5
        };
        self.zoom = (self.zoom * factor).clamp(1.0, MAX_ZOOM);
        self.scroll_to(anchor - place * self.length());
    }

    /// If `time` is off screen, scrolls it to `place`: 0 is the left edge, 1
    /// the right.
    pub(super) fn reveal(&mut self, time: f64, place: f64) {
        if !(self.start..=self.start + self.length()).contains(&time) {
            self.scroll_to(time - place * self.length());
        }
    }

    fn x(&self, lane: Rect, time: f64) -> f32 {
        lane.left() + ((time - self.start) / self.length()) as f32 * lane.width()
    }

    fn time(&self, lane: Rect, x: f32) -> f64 {
        self.start + f64::from((x - lane.left()) / lane.width()) * self.length()
    }
}

/// Seconds between ruler labels, so that they stay at least
/// [`MIN_LABEL_GAP`] apart.
fn label_step(points_per_second: f32) -> f64 {
    [1.0, 2.0, 5.0, 10.0, 15.0]
        .into_iter()
        .find(|step| *step as f32 * points_per_second >= MIN_LABEL_GAP)
        .unwrap_or(30.0)
}

impl Editor {
    pub(super) fn timeline(&mut self, ui: &mut Ui) {
        let panel = ui.max_rect();
        ui.painter()
            .hline(panel.x_range(), panel.top() + 0.5, theme::border());

        let left = panel.left() + MARGIN;
        let width = panel.width() - MARGIN * 2.0;
        let row = |top: f32, height: f32| {
            Rect::from_min_size(pos2(left, panel.top() + top), vec2(width, height))
        };
        self.timeline_header(ui, row(17.0, 40.0));

        let ruler = row(73.0, 24.0);
        let lane = row(121.0, 72.0);
        self.navigate(ui, ruler, lane);
        self.ruler(ui, ruler);
        self.lane(ui, lane);
        self.draw_playhead(ui, ruler.union(lane));
    }

    fn timeline_header(&mut self, ui: &mut Ui, header: Rect) {
        self.go_to_field(
            ui,
            Rect::from_min_size(header.min + vec2(0.0, 2.0), vec2(96.0, 36.0)),
        );

        let zoom_in = pos2(
            header.right() - widgets::ICON_BUTTON / 2.0,
            header.center().y,
        );
        let zoom_out = zoom_in - vec2(widgets::ICON_BUTTON, 0.0);
        if widgets::icon_button(ui, zoom_out, icons::ZOOM_OUT, "Zoom out", theme::TEXT).clicked() {
            self.view.zoom_by(0.5, self.playhead);
        }
        if widgets::icon_button(ui, zoom_in, icons::ZOOM_IN, "Zoom in", theme::TEXT).clicked() {
            self.view.zoom_by(2.0, self.playhead);
        }
    }

    /// Type a time and press Enter to move the playhead there.
    fn go_to_field(&mut self, ui: &mut Ui, rect: Rect) {
        let time = timecode::parse(&self.go_to);
        let background = ui.painter().add(Shape::Noop);
        let field = ui
            .put(
                rect,
                TextEdit::singleline(&mut self.go_to)
                    .id(Id::unique("go to"))
                    .font(theme::label_font())
                    .frame(Frame::NONE.inner_margin(Margin::symmetric(12, 0)))
                    .align(Align2::LEFT_CENTER)
                    .min_size(rect.size())
                    .desired_width(rect.width()),
            )
            .on_hover_text("Go to time (hours:minutes:seconds)");

        let stroke = if time.is_none() {
            Stroke::new(1.0, theme::DANGER)
        } else if field.has_focus() {
            Stroke::new(1.0, theme::PRIMARY)
        } else {
            theme::border()
        };
        ui.painter().set(
            background,
            RectShape::new(
                rect,
                theme::RADIUS_M,
                theme::BACKGROUND,
                stroke,
                StrokeKind::Inside,
            ),
        );

        if field.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && let Some(time) = time
        {
            self.seek(time);
            self.view.reveal(self.playhead, 0.5);
        }
    }

    /// Click or drag to move the playhead, scroll to pan.
    fn navigate(&mut self, ui: &Ui, ruler: Rect, lane: Rect) {
        let area = ruler.union(lane);
        let response = ui.interact(area, Id::unique("timeline area"), Sense::click_and_drag());
        if let Some(pointer) = response.interact_pointer_pos() {
            self.seek(self.view.time(lane, pointer.x));
        }
        if response.contains_pointer() {
            let delta = ui.input(|i| i.smooth_scroll_delta());
            let points = if delta.x == 0.0 { delta.y } else { delta.x };
            if points != 0.0 {
                let seconds = f64::from(points / lane.width()) * self.view.length();
                self.view.scroll_to(self.view.start - seconds);
            }
        }
    }

    fn ruler(&self, ui: &Ui, ruler: Rect) {
        let painter = ui.painter().with_clip_rect(ruler);
        painter.hline(ruler.x_range(), ruler.bottom() - 0.5, theme::border());

        let step = label_step(ruler.width() / self.view.length() as f32);
        let mut time = (self.view.start / step).floor() * step;
        while time <= self.view.start + self.view.length() + step {
            let x = self.view.x(ruler, time);
            // The first and last labels sit inside the timeline's ends.
            let align = if time <= 0.0 {
                Align2::LEFT_CENTER
            } else if time >= TIMELINE_LENGTH {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            };
            if time <= TIMELINE_LENGTH {
                painter.text(
                    pos2(x, ruler.top() + 11.5),
                    align,
                    timecode::short(time),
                    theme::label_font(),
                    theme::TEXT_MUTED,
                );
            }
            time += step;
        }
    }

    fn lane(&self, ui: &Ui, lane: Rect) {
        let painter = ui.painter().with_clip_rect(lane);
        painter.rect_filled(lane, theme::RADIUS_M, theme::BACKGROUND);

        let clip = Rect::from_x_y_ranges(
            self.view.x(lane, 0.0)..=self.view.x(lane, self.clip.duration),
            lane.y_range(),
        );
        // A light rounded shape forms the handles and the border around the body.
        painter.rect_filled(clip, theme::RADIUS_M, theme::TEXT);
        let body = clip.shrink2(vec2(HANDLE_WIDTH, 2.0));
        painter.rect_filled(body, CornerRadius::ZERO, theme::PRIMARY);
        for x in [
            clip.left() + HANDLE_WIDTH / 2.0,
            clip.right() - HANDLE_WIDTH / 2.0,
        ] {
            let grip = Rect::from_center_size(pos2(x, clip.center().y), vec2(2.0, 16.0));
            painter.rect_filled(grip, 1.0, theme::SURFACE);
        }

        // The text stays in view when the clip starts off screen.
        let text_left = body.left().max(lane.left()) + 12.0;
        let painter = painter.with_clip_rect(body.intersect(lane));
        for (y, text) in [
            (27.0, self.clip.name.clone()),
            (46.0, timecode::short(self.clip.duration)),
        ] {
            painter.text(
                pos2(text_left, clip.top() + y),
                Align2::LEFT_CENTER,
                text,
                theme::label_font(),
                theme::ON_PRIMARY,
            );
        }
    }

    fn draw_playhead(&self, ui: &Ui, track: Rect) {
        // Half the knob may hang over either end of the timeline.
        let painter = ui.painter().with_clip_rect(track.expand2(vec2(6.0, 16.0)));
        let x = self.view.x(track, self.playhead);
        let knob = Rect::from_min_size(pos2(x - 6.0, track.top()), vec2(12.0, 12.0));
        let line = Rect::from_min_max(
            pos2(x - 1.0, knob.bottom() - 1.0),
            pos2(x + 1.0, track.bottom() + 16.0),
        );
        painter.rect_filled(line, 0.0, theme::DANGER);
        let radius = CornerRadius {
            nw: 3,
            ne: 3,
            sw: 6,
            se: 6,
        };
        painter.rect_filled(knob, radius, theme::DANGER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_anchor_in_place() {
        let lane = Rect::from_min_size(pos2(24.0, 0.0), vec2(1392.0, 72.0));
        let mut view = View::default();
        let before = view.x(lane, 12.0);
        view.zoom_by(2.0, 12.0);
        assert!((view.x(lane, 12.0) - before).abs() < 0.01);
        assert!((view.time(lane, before) - 12.0).abs() < 0.001);
    }

    #[test]
    fn view_stays_inside_the_timeline() {
        let mut view = View::default();
        view.zoom_by(0.5, 0.0);
        assert_eq!((view.zoom, view.start), (1.0, 0.0));
        view.zoom_by(4.0, 30.0);
        view.scroll_to(100.0);
        assert_eq!(view.start + view.length(), TIMELINE_LENGTH);
        view.zoom_by(0.25, 30.0);
        assert_eq!(view.start, 0.0);
    }

    #[test]
    fn ruler_labels_keep_their_distance() {
        assert_eq!(label_step(1392.0 / 30.0), 5.0);
        for width in [900.0, 1392.0, 3800.0] {
            for zoom in [1.0, 2.0, 4.0, 16.0] {
                let scale = width / 30.0 * zoom;
                assert!(label_step(scale) as f32 * scale >= MIN_LABEL_GAP);
            }
        }
    }
}
