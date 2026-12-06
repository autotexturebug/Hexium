#![cfg_attr(not(windows), allow(dead_code))]

mod app;
mod config;
mod installer;
mod launcher;
mod protocol;
mod registry;
mod updater;
mod voice;

use anyhow::Result;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let uri = args.first().cloned().unwrap_or_default();
    let parsed = protocol::parse_uri(&uri).unwrap_or_default();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 390.0])
            .with_min_inner_size([460.0, 340.0])
            .with_title("Hexium"),
        ..Default::default()
    };
    eframe::run_native("Hexium", options, Box::new(move |_cc| {
        Ok(Box::new(app::HexiumApp::new(parsed)))
    }))
}
