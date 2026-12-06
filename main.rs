#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod client;
mod discord;
mod protocol;
mod updater;

fn main() -> eframe::Result<()> {
    let launch = std::env::args().nth(1).map(|s| protocol::LaunchRequest::parse(&s));
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([420.0, 230.0])
            .with_min_inner_size([420.0, 230.0])
            .with_max_inner_size([420.0, 230.0])
            .with_title("Hexium Launcher"),
        ..Default::default()
    };
    eframe::run_native(
        "Hexium Launcher",
        options,
        Box::new(move |_cc| Ok(Box::new(app::HexiumApp::new(launch)))),
    )
}
