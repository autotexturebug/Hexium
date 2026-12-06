use eframe::egui;
use std::{sync::{Arc, Mutex}, thread};
use crate::{config, installer, launcher, protocol::JoinRequest, registry};

pub struct HexiumApp {
    request: JoinRequest,
    year: String,
    place_id: String,
    ticket: String,
    job_id: String,
    status: Arc<Mutex<String>>,
    busy: bool,
}

impl HexiumApp {
    pub fn new(request: JoinRequest) -> Self {
        let year = if request.year.is_empty() { "2020".into() } else { request.year.clone() };
        Self { place_id: request.place_id.clone(), ticket: request.ticket.clone(), job_id: request.job_id.clone(), request, year,
            status: Arc::new(Mutex::new("Ready".into())), busy: false }
    }

    fn start_task(&mut self, install_only: bool) {
        if self.busy { return; }
        self.busy = true;
        let status = self.status.clone();
        let year = self.year.clone();
        let request = JoinRequest { place_id: self.place_id.trim().into(), ticket: self.ticket.clone(), year, job_id: self.job_id.clone() };
        thread::spawn(move || {
            let result = (|| -> anyhow::Result<()> {
                let root = config::data_dir()?;
                std::fs::create_dir_all(&root)?;
                launcher::write_log(&root, "Launcher session started");
                registry::register_protocols(&root)?;
                if install_only {
                    *status.lock().unwrap() = format!("Installing {} client...", request.year);
                    installer::install(&root, &request.year)?;
                } else {
                    if request.place_id.is_empty() { anyhow::bail!("Enter a place ID."); }
                    if request.ticket.trim().is_empty() { anyhow::bail!("The game link did not contain a join ticket."); }
                    *status.lock().unwrap() = "Preparing client and connecting...".into();
                    launcher::launch(&root, request)?;
                }
                Ok(())
            })();
            *status.lock().unwrap() = match result { Ok(()) => "Finished".into(), Err(e) => format!("Error: {e:#}") };
        });
    }
}

impl eframe::App for HexiumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Ok(status) = self.status.lock() {
            if status == "Finished" || status.starts_with("Error:") { self.busy = false; }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("Hexium");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(format!("v{}", config::LAUNCHER_VERSION)); });
            });
            ui.separator();
            ui.label("Roblox revival launcher");
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label("Client version");
                egui::ComboBox::from_id_source("client_year").selected_text(format!("{} client", self.year))
                    .show_ui(ui, |ui| { for y in ["2021", "2020", "2018", "2016", "2015"] { ui.selectable_value(&mut self.year, y.into(), y); } });
            });
            ui.add_space(6.0);
            ui.label("Place ID");
            ui.add(egui::TextEdit::singleline(&mut self.place_id).hint_text("Place ID").desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.label("Join ticket");
            ui.add(egui::TextEdit::singleline(&mut self.ticket).password(true).hint_text("Provided by a game link").desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.label("Job ID (optional)");
            ui.add(egui::TextEdit::singleline(&mut self.job_id).hint_text("Server job ID").desired_width(f32::INFINITY));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.busy, egui::Button::new("Install / Repair Client")).clicked() { self.start_task(true); }
                if ui.add_enabled(!self.busy, egui::Button::new("Play")).clicked() { self.start_task(false); }
                if ui.add_enabled(!self.busy, egui::Button::new("Unregister")).clicked() {
                    let result = registry::uninstall();
                    *self.status.lock().unwrap() = match result { Ok(()) => "Protocol handlers removed".into(), Err(e) => format!("Error: {e:#}") };
                }
            });
            ui.add_space(12.0);
            ui.separator();
            ui.label("Status");
            let text = self.status.lock().map(|s| s.clone()).unwrap_or_else(|_| "Status unavailable".into());
            ui.label(text);
            ui.add_space(4.0);
            ui.small("Logs: %LOCALAPPDATA%\\Hexium\\launcher.log");
        });
    }
}
