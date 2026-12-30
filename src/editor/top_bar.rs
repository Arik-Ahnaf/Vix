use eframe::egui::{Image, Rect, StrokeKind, Ui, pos2, vec2};

use super::{Editor, MARGIN};
use crate::{icons, theme, widgets};

/// The modes and the width of each pill.
const MODES: [(&str, f32); 3] = [
    ("Editor", 76.0),
    ("Compressor", 125.0),
    ("Audio extractor", 149.0),
];

impl Editor {
    pub(super) fn top_bar(&mut self, ui: &mut Ui) {
        let bar = ui.max_rect();
        // The bottom pixel is the border, so content centres just above it.
        let middle = bar.center().y - 0.5;
        ui.painter()
            .hline(bar.x_range(), bar.bottom() - 0.5, theme::border());

        let logo = Rect::from_min_size(pos2(bar.left() + MARGIN, middle - 16.0), vec2(32.0, 32.0));
        ui.painter()
            .rect_filled(logo, theme::RADIUS_M, theme::PRIMARY);
        icons::paint(ui, icons::FILM, logo.center(), theme::ON_PRIMARY);
        let wordmark =
            Rect::from_min_size(pos2(logo.right() + 8.0, middle - 14.0), vec2(36.0, 28.0));
        Image::new(icons::WORDMARK)
            .tint(theme::TEXT)
            .paint_at(ui, wordmark);
        ui.painter().vline(
            wordmark.right() + 16.5,
            middle - 12.0..=middle + 12.0,
            theme::border(),
        );

        // Undo and redo do nothing until the timeline can be edited.
        let history = wordmark.right() + 33.0;
        for (i, (icon, name)) in [(icons::UNDO, "Undo"), (icons::REDO, "Redo")]
            .into_iter()
            .enumerate()
        {
            let x = history + widgets::ICON_BUTTON * (i as f32 + 0.5);
            widgets::icon_button(ui, pos2(x, middle), icon, name, theme::TEXT);
        }

        mode_switch(ui, bar, middle);

        // Import and export do nothing until there is a video backend.
        let right_top = pos2(bar.right() - MARGIN, middle - 18.0);
        widgets::button(ui, right_top, icons::DOWNLOAD, "Export", true);
        widgets::button(
            ui,
            right_top - vec2(118.0, 0.0),
            icons::UPLOAD,
            "Import",
            false,
        );
    }
}

fn mode_switch(ui: &Ui, bar: Rect, middle: f32) {
    let gap = 4.0;
    let inset = 5.0;
    let tabs: f32 = MODES.iter().map(|(_, width)| width).sum();
    let width = tabs + gap * (MODES.len() - 1) as f32 + inset * 2.0;
    // The design sets the switch 19.5 px left of the window's centre, midway
    // between the groups on either side of it.
    let left = bar.center().x - 19.5 - width / 2.0;
    let switch = Rect::from_min_size(pos2(left, middle - 22.0), vec2(width, 44.0));
    ui.painter().rect(
        switch,
        22.0,
        theme::BACKGROUND,
        theme::border(),
        StrokeKind::Inside,
    );

    let mut x = switch.left() + inset;
    for (i, (label, width)) in MODES.into_iter().enumerate() {
        let rect = Rect::from_min_size(pos2(x, switch.top() + inset), vec2(width, 34.0));
        let active = i == 0;
        let tab = widgets::mode_tab(ui, rect, label, active);
        if !active {
            tab.on_hover_text("Not available yet");
        }
        x += width + gap;
    }
}
