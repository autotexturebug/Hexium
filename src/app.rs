
use eframe::egui;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
};

use crate::{config, installer, launcher, protocol::JoinRequest, registry};

pub struct HexiumApp {
    year: String,
    place_id: String,
    ticket: String,
    job_id: String,
    status: Arc<Mutex<String>>,
    busy: bool,
    auto_launch: bool,
    logo: Option<egui::TextureHandle>,
    update_check_done: Arc<AtomicBool>,
    startup_checking: bool,
    year_auto: bool,
}

impl HexiumApp {
    pub fn new(request: JoinRequest, raw_url: String) -> Self {
        let auto_launch =
            !request.place_id.trim().is_empty() && !request.ticket.trim().is_empty();

        let year_auto = request.year.is_empty();
        let status = Arc::new(Mutex::new("Checking for updates...".into()));
        let update_check_done = Arc::new(AtomicBool::new(false));

        let mut startup_checking = false;

        if let Ok(root) = config::data_dir() {
            startup_checking = true;

            let update_root = root.clone();
            let done = update_check_done.clone();
            let status_update = status.clone();

            thread::spawn(move || {
                match crate::updater::try_start_update(&update_root, &raw_url) {
                    Ok(true) => std::process::exit(0),
                    Ok(false) => {}
                    Err(error) => launcher::write_log(
                        &update_root,
                        &format!("Launcher update check failed: {error:#}"),
                    ),
                }

                *status_update.lock().unwrap() = "Ready".into();
                done.store(true, Ordering::Release);
            });
        } else {
            *status.lock().unwrap() = "Ready".into();
            update_check_done.store(true, Ordering::Release);
        }

        Self {
            year: if request.year.is_empty() {
                "2020".into()
            } else {
                request.year
            },
            place_id: request.place_id,
            ticket: request.ticket,
            job_id: request.job_id,
            status,
            busy: false,
            auto_launch,
            logo: None,
            update_check_done,
            startup_checking,
            year_auto,
        }
    }

    fn start_task(&mut self, install_only: bool) {
        if self.busy || self.startup_checking {
            return;
        }

        self.busy = true;

        let status = self.status.clone();

        let year = if self.year_auto && !install_only {
            String::new()
        } else {
            self.year.clone()
        };

        let request = JoinRequest {
            place_id: self.place_id.trim().to_owned(),
            ticket: self.ticket.clone(),
            year,
            job_id: self.job_id.clone(),
        };

        thread::spawn(move || {
            let result = (|| -> anyhow::Result<()> {
                let root = config::data_dir()?;
                std::fs::create_dir_all(&root)?;

                launcher::write_log(&root, "Launcher session started");
                launcher::cleanup_old_updates(&root);

                registry::register_protocols(&root)?;
                registry::verify(&root)?;

                if install_only {
                    *status.lock().unwrap() =
                        format!("Installing {} client...", request.year);

                    installer::install(&root, &request.year)?;
                } else {
                    if request.place_id.is_empty() {
                        anyhow::bail!("Enter a place ID.");
                    }

                    if !request
                        .place_id
                        .chars()
                        .all(|character| character.is_ascii_digit())
                    {
                        anyhow::bail!("Place ID must contain digits only.");
                    }

                    if request.ticket.trim().is_empty() {
                        anyhow::bail!("The game link did not contain a join ticket.");
                    }

                    *status.lock().unwrap() =
                        "Preparing the client and connecting...".into();

                    launcher::launch(&root, request)?;
                }

                Ok(())
            })();

            *status.lock().unwrap() = match result {
                Ok(()) => "Finished".into(),
                Err(error) => format!("Error: {error:#}"),
            };
        });
    }

    fn open_path(path: PathBuf) {
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("explorer.exe")
                .arg(path)
                .spawn();
        }

        #[cfg(not(windows))]
        let _ = path;
    }
}

impl eframe::App for HexiumApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.logo.is_none() {
            if let Ok(decoded) =
                image::load_from_memory(include_bytes!("../assets/hexium_logo.png"))
            {
                let rgba = decoded.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];

                self.logo = Some(ctx.load_texture(
                    "hexium-logo",
                    egui::ColorImage::from_rgba_unmultiplied(
                        size,
                        rgba.as_raw(),
                    ),
                    egui::TextureOptions::LINEAR,
                ));
            }
        }

        if self.startup_checking
            && self.update_check_done.load(Ordering::Acquire)
        {
            self.startup_checking = false;
        }

        if let Ok(status) = self.status.lock() {
            if status.as_str() == "Finished" || status.starts_with("Error:") {
                self.busy = false;
            }
        }

        if self.auto_launch && !self.busy && !self.startup_checking {
            self.auto_launch = false;
            self.start_task(false);
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(250));

        let mut visuals = egui::Visuals::dark();

        visuals.panel_fill = egui::Color32::from_rgb(17, 18, 22);
        visuals.window_fill = egui::Color32::from_rgb(23, 24, 29);
        visuals.extreme_bg_color = egui::Color32::from_rgb(10, 11, 14);
        visuals.widgets.noninteractive.bg_fill =
            egui::Color32::from_rgb(31, 32, 39);
        visuals.selection.bg_fill =
            egui::Color32::from_rgb(174, 34, 54);
        visuals.hyperlink_color =
            egui::Color32::from_rgb(255, 86, 99);

        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if let Some(logo) = &self.logo {
                    ui.add(egui::Image::new((
                        logo.id(),
                        egui::vec2(220.0, 66.0),
                    )));
                } else {
                    ui.heading(
                        egui::RichText::new("HEXIUM")
                            .color(egui::Color32::from_rgb(239, 55, 74))
                            .size(34.0)
                            .strong(),
                    );
                }

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "v{}",
                                config::LAUNCHER_VERSION
                            ))
                            .color(egui::Color32::GRAY),
                        );
                    },
                );
            });

            ui.add_space(2.0);

            ui.label(
                egui::RichText::new("ROBLOX REVIVAL LAUNCHER")
                    .size(10.0)
                    .color(egui::Color32::from_rgb(240, 78, 91))
                    .strong(),
            );

            ui.separator();
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("Client version");

                let selected = if self.year_auto {
                    "Auto detect".to_owned()
                } else {
                    format!("{} client", self.year)
                };

                egui::ComboBox::from_id_salt("client_year")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.year_auto,
                            true,
                            "Auto detect",
                        );

                        for year in ["2021", "2020", "2018", "2016", "2015"] {
                            if ui
                                .selectable_value(
                                    &mut self.year,
                                    year.into(),
                                    year,
                                )
                                .clicked()
                            {
                                self.year_auto = false;
                            }
                        }
                    });
            });

            ui.add_space(8.0);

            ui.label("Place ID");

            ui.add(
                egui::TextEdit::singleline(&mut self.place_id)
                    .hint_text("Enter a place ID")
                    .desired_width(f32::INFINITY),
            );

            ui.add_space(7.0);
            ui.label("Join ticket");

            ui.add(
                egui::TextEdit::singleline(&mut self.ticket)
                    .password(true)
                    .hint_text("Filled automatically from a Hexium game link")
                    .desired_width(f32::INFINITY),
            );

            ui.add_space(7.0);
            ui.label("Job ID (optional)");

            ui.add(
                egui::TextEdit::singleline(&mut self.job_id)
                    .hint_text("Specific server ID")
                    .desired_width(f32::INFINITY),
            );

            ui.add_space(15.0);

            ui.horizontal(|ui| {
                let play = egui::Button::new(
                    egui::RichText::new("PLAY").strong(),
                )
                .fill(egui::Color32::from_rgb(185, 34, 56))
                .min_size(egui::vec2(110.0, 34.0));

                if ui
                    .add_enabled(
                        !self.busy && !self.startup_checking,
                        play,
                    )
                    .clicked()
                {
                    self.start_task(false);
                }

                if ui
                    .add_enabled(
                        !self.busy && !self.startup_checking,
                        egui::Button::new("Install / Repair")
                            .min_size(egui::vec2(130.0, 34.0)),
                    )
                    .clicked()
                {
                    self.start_task(true);
                }

                if ui
                    .add_enabled(
                        !self.busy && !self.startup_checking,
                        egui::Button::new("Unregister")
                            .min_size(egui::vec2(92.0, 34.0)),
                    )
                    .clicked()
                {
                    let status = self.status.clone();

                    thread::spawn(move || {
                        let result = registry::unregister_protocols();

                        *status.lock().unwrap() = match result {
                            Ok(()) => "Protocol handlers removed".into(),
                            Err(error) => format!("Error: {error:#}"),
                        };
                    });
                }
            });

            ui.add_space(12.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("STATUS")
                        .color(egui::Color32::from_rgb(240, 78, 91))
                        .strong(),
                );

                let value = self
                    .status
                    .lock()
                    .map(|status| status.clone())
                    .unwrap_or_else(|_| "Status unavailable".into());

                ui.label(value);
            });

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if ui.small_button("Open logs").clicked() {
                    if let Ok(root) = config::data_dir() {
                        let _ = std::process::Command::new("notepad.exe")
                            .arg(root.join("launcher.log"))
                            .spawn();
                    }
                }

                if ui.small_button("Open install folder").clicked() {
                    if let Ok(root) = config::data_dir() {
                        Self::open_path(root);
                    }
                }

                if ui.small_button("Uninstall Hexium").clicked() {
                    let status = self.status.clone();
                    let root = config::data_dir().ok();

                    thread::spawn(move || {
                        if let Some(root) = root {
                            let result = registry::uninstall(&root);

                            *status.lock().unwrap() = match result {
                                Ok(()) => {
                                    "Uninstall scheduled. Close Hexium to finish."
                                        .into()
                                }
                                Err(error) => format!("Error: {error:#}"),
                            };
                        }
                    });
                }
            });

            ui.with_layout(
                egui::Layout::bottom_up(egui::Align::LEFT),
                |ui| {
                    ui.small(
                        egui::RichText::new("Hexium • Phoenix build")
                            .color(egui::Color32::from_gray(95)),
                    );
                },
            );
        });
    }
}
