#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;
mod icons;
mod theme;
mod timecode;
mod widgets;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("Vix")
            .with_app_id("vix")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 640.0])
            // With fractional scaling on Wayland the monitor is reported too
            // small, and the clamp would shrink the window. Windows needs it.
            .with_clamp_size_to_monitor_size(cfg!(windows)),
        ..Default::default()
    };
    eframe::run_native(
        "vix",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            theme::install(&cc.egui_ctx);
            Ok(Box::new(App {
                editor: editor::Editor::new(&cc.egui_ctx),
            }))
        }),
    )
}

struct App {
    editor: editor::Editor,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.editor.show(ui);
    }
}
