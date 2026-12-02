#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anim;
mod app;
mod camera;
mod game;
mod scores;
mod theme;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([740.0, 680.0])
            .with_min_inner_size([420.0, 480.0])
            .with_title("Сапёр · sapper-rs"),
        ..Default::default()
    };

    eframe::run_native(
        "sapper-rs",
        options,
        Box::new(|cc| Ok(Box::new(app::SapperApp::new(cc)))),
    )
}
