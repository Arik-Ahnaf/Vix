//! Controls from the design's "Components" frame. Each is placed at an exact
//! rectangle.

use eframe::egui::{
    Align2, Color32, CornerRadius, Id, ImageSource, Pos2, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::{icons, theme};

/// Size of a ghost icon button, including its empty margin.
pub const ICON_BUTTON: f32 = 40.0;

/// Makes `rect` clickable, names it for screen readers and shows keyboard focus.
fn clickable(ui: &Ui, rect: Rect, name: &str, radius: f32) -> Response {
    let response = ui.interact(rect, Id::unique(("vix", name)), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            radius + 1.0,
            Stroke::new(2.0, theme::TEXT),
            StrokeKind::Outside,
        );
    }
    response
}

fn fill_for(response: &Response, color: Color32) -> Color32 {
    if response.hovered() {
        theme::hovered(color)
    } else {
        color
    }
}

pub fn icon_button(
    ui: &Ui,
    center: Pos2,
    icon: ImageSource<'static>,
    name: &str,
    color: Color32,
) -> Response {
    let rect = Rect::from_center_size(center, Vec2::splat(ICON_BUTTON));
    let response = clickable(ui, rect, name, theme::RADIUS_M);
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, theme::RADIUS_M, theme::SURFACE_RAISED);
    }
    icons::paint(ui, icon, center, color);
    response.on_hover_text(name)
}

/// The round blue play/pause button.
pub fn play_button(ui: &Ui, center: Pos2, icon: ImageSource<'static>, name: &str) -> Response {
    let radius = 24.0;
    let rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
    let response = clickable(ui, rect, "Play or pause", radius);
    ui.painter()
        .circle_filled(center, radius, fill_for(&response, theme::PRIMARY));
    icons::paint(ui, icon, center, theme::ON_PRIMARY);
    response.on_hover_text(name)
}

/// A 36 px high button with an icon and a label. `right_top` is its top right corner.
pub fn button(
    ui: &Ui,
    right_top: Pos2,
    icon: ImageSource<'static>,
    label: &str,
    primary: bool,
) -> Response {
    let (fill, text) = if primary {
        (theme::PRIMARY, theme::ON_PRIMARY)
    } else {
        (theme::SURFACE_RAISED, theme::TEXT)
    };
    let size = vec2(110.0, 36.0);
    let rect = Rect::from_min_size(right_top - vec2(size.x, 0.0), size);
    let response = clickable(ui, rect, label, theme::RADIUS_M);
    ui.painter()
        .rect_filled(rect, theme::RADIUS_M, fill_for(&response, fill));
    let middle = rect.center().y;
    icons::paint(ui, icon, pos2(rect.left() + 26.0, middle), text);
    ui.painter().text(
        pos2(rect.left() + 44.0, middle),
        Align2::LEFT_CENTER,
        label,
        theme::label_font(),
        text,
    );
    response
}

/// A tool in the floating rail: an icon above its label.
pub fn tool_button(
    ui: &Ui,
    rect: Rect,
    icon: ImageSource<'static>,
    label: &str,
    active: bool,
) -> Response {
    let response = clickable(ui, rect, label, theme::RADIUS_M);
    if active || response.hovered() {
        ui.painter()
            .rect_filled(rect, theme::RADIUS_M, theme::SURFACE_RAISED);
    }
    let (icon_color, text_color) = if active {
        (theme::PRIMARY, theme::TEXT)
    } else {
        (theme::TEXT, theme::TEXT_MUTED)
    };
    let center = rect.center().x;
    icons::paint(ui, icon, pos2(center, rect.top() + 18.0), icon_color);
    ui.painter().text(
        pos2(center, rect.top() + 44.0),
        Align2::CENTER_CENTER,
        label,
        theme::label_font(),
        text_color,
    );
    response
}

/// One pill in the mode switch.
pub fn mode_tab(ui: &Ui, rect: Rect, label: &str, active: bool) -> Response {
    let response = clickable(ui, rect, label, rect.height() / 2.0);
    let radius = CornerRadius::same((rect.height() / 2.0) as u8);
    if active {
        ui.painter().rect_filled(rect, radius, theme::PRIMARY);
    }
    let color = if active {
        theme::ON_PRIMARY
    } else {
        theme::TEXT_MUTED
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        theme::label_font(),
        color,
    );
    response
}
