//! The editor page, built from "Video Editor 1 · Razor only" in the design.
//!
//! There is no video backend yet. The clip is sample data, and playing only
//! moves the playhead.

mod preview;
mod timeline;
mod top_bar;

use eframe::egui::{CentralPanel, Context, Frame, Panel, TextureHandle, Ui};

use crate::theme;

const TOP_BAR_HEIGHT: f32 = 72.0;
const TIMELINE_HEIGHT: f32 = 248.0;
/// Space between the window edge and the content.
const MARGIN: f32 = 24.0;

struct Clip {
    name: String,
    duration: f64,
}

pub struct Editor {
    clip: Clip,
    /// Stands in for the video frame.
    sample_frame: TextureHandle,
    /// Playhead position in seconds.
    playhead: f64,
    playing: bool,
    muted: bool,
    razor: bool,
    view: timeline::View,
    go_to: String,
}

impl Editor {
    pub fn new(ctx: &Context) -> Self {
        Self {
            clip: Clip {
                name: "beach_sunset.mp4".to_owned(),
                duration: 24.0,
            },
            sample_frame: preview::sample_frame(ctx),
            playhead: 12.04,
            playing: false,
            muted: false,
            razor: true,
            view: timeline::View::default(),
            go_to: "00:00:00".to_owned(),
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.advance(ui);
        Panel::top("top bar")
            .exact_size(TOP_BAR_HEIGHT)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.fill(theme::SURFACE))
            .show(ui, |ui| self.top_bar(ui));
        Panel::bottom("timeline")
            .exact_size(TIMELINE_HEIGHT)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::NONE.fill(theme::SURFACE))
            .show(ui, |ui| self.timeline(ui));
        CentralPanel::default()
            .frame(Frame::NONE.fill(theme::BACKGROUND))
            .show(ui, |ui| self.preview(ui));
    }

    fn seek(&mut self, time: f64) {
        self.playhead = time.clamp(0.0, self.clip.duration);
    }

    fn toggle_playing(&mut self) {
        self.playing = !self.playing;
        if self.playing && self.playhead >= self.clip.duration {
            self.playhead = 0.0;
        }
    }

    /// Moves the playhead by the time since the last frame while playing.
    fn advance(&mut self, ui: &Ui) {
        if !self.playing {
            return;
        }
        self.seek(self.playhead + f64::from(ui.input(|i| i.stable_dt.min(0.1))));
        self.view.reveal(self.playhead, 0.0);
        if self.playhead >= self.clip.duration {
            self.playing = false;
        }
        ui.ctx().request_repaint();
    }
}
