#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;

mod app;
mod config;
mod discord_rpc;
mod fps_unlocker;
mod installer;
mod key_resign;
mod launcher;
mod process_hardening;
mod process_lock;
mod protocol;
mod registry;
mod updater;
mod voice;

fn main() -> eframe::Result<()> {
    let args:Vec<String>=std::env::args().skip(1).collect();
    if args.first().map(String::as_str)==Some("--apply-update") {
        if let Err(error)=updater::apply_update(&args){if let Ok(root)=config::data_dir(){launcher::write_log(&root,&format!("Launcher update failed: {error:#}"));}}
        return Ok(());
    }
    if args.first().map(String::as_str)==Some("--uninstall") {
        if let Ok(root)=config::data_dir(){let _=registry::uninstall(&root);}
        return Ok(());
    }
    if args.first().map(String::as_str)==Some("--unregister") {let _=registry::unregister_protocols();return Ok(());}
    let raw=args.first().cloned().unwrap_or_default();
    let parse_result=protocol::parse_uri(&raw);
    let parsed=match &parse_result{Ok(value)=>value.clone(),Err(_)=>protocol::JoinRequest::default()};
    if let Ok(root)=config::data_dir(){
        if let Err(error)=&parse_result{launcher::write_log(&root,&format!("Invalid Hexium game link: {error:#}"));}
        let _=std::fs::create_dir_all(&root);
        if let Err(error)=updater::install_launcher_copy(&root){launcher::write_log(&root,&format!("Launcher installation copy failed: {error:#}"));}
        if let Err(error)=registry::register_protocols(&root){launcher::write_log(&root,&format!("Protocol registration failed: {error:#}"));}
        launcher::cleanup_old_updates(&root);
    }
    let options=eframe::NativeOptions{
        viewport:egui::ViewportBuilder::default().with_inner_size([620.0,570.0]).with_min_inner_size([560.0,510.0]).with_title("Hexium Launcher"),
        ..Default::default()
    };
    eframe::run_native("Hexium Launcher",options,Box::new(move |_cc|Ok(Box::new(app::HexiumApp::new(parsed,raw)))))
}
