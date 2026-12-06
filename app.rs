use eframe::egui;
use crate::{client, protocol::LaunchRequest};
pub struct HexiumApp { request: LaunchRequest, status: String, busy: bool, logs: Vec<String>, last_pid: Option<u32> }
impl HexiumApp {
 pub fn new(request: Option<LaunchRequest>) -> Self { Self { request:request.unwrap_or_default(), status:"Ready to launch Hexium".into(), busy:false, logs:vec![], last_pid:None } }
 fn log(&mut self,s:String){self.status=s.clone();self.logs.push(s);if self.logs.len()>8{self.logs.remove(0);}}
 fn install_only(&mut self){ if self.busy{return} self.busy=true; let p=client::profile(&self.request.year); let mut messages=Vec::new(); let result=client::install(&p,&mut |s|messages.push(s)); for m in messages{self.log(m)} match result{Ok(path)=>self.log(format!("Installed: {}",path.display())),Err(e)=>self.log(format!("Installation failed: {e:#}"))} self.busy=false; }
 fn run_join(&mut self){ if self.busy{return} self.busy=true; let req=self.request.clone(); let _=crate::protocol::register_windows(); let mut messages=Vec::new(); let result=client::join(&req,&mut |s|messages.push(s)); for m in messages {self.log(m)} match result {Ok(mut child)=>{self.last_pid=Some(child.id());self.log(format!("Hexium client started (PID {}).",child.id()));},Err(e)=>self.log(format!("Launch failed: {e:#}"))} self.busy=false; }
}
impl eframe::App for HexiumApp {
 fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
  egui::CentralPanel::default().show(ctx,|ui|{
   ui.vertical_centered(|ui|{ui.heading("HEXIUM");ui.label("Roblox revival launcher");}); ui.add_space(10.0);
   ui.horizontal(|ui|{ui.label("Client version");egui::ComboBox::from_id_salt("year").selected_text(format!("{} client",self.request.year)).show_ui(ui,|ui|{for y in ["2020","2021","2018","2016","2015"]{ui.selectable_value(&mut self.request.year,y.into(),y);}});});
   ui.horizontal(|ui|{ui.label("Place ID");ui.text_edit_singleline(&mut self.request.place_id);});
   ui.horizontal(|ui|{ui.label("Join ticket");ui.add(egui::TextEdit::singleline(&mut self.request.ticket).password(true));});
   ui.horizontal(|ui|{ui.label("Server ID");ui.text_edit_singleline(&mut self.request.job_id);});
   ui.add_space(8.0);
   ui.horizontal(|ui|{if ui.add_enabled(!self.busy,egui::Button::new("Install Client").min_size([180.0,34.0].into())).clicked(){self.install_only();} if ui.add_enabled(!self.busy,egui::Button::new("Join Game").min_size([180.0,34.0].into())).clicked(){self.run_join();}});
   ui.label(&self.status);
   if let Some(pid)=self.last_pid{ui.label(format!("Game process: {pid}"));}
   ui.separator();ui.label("Activity");for line in self.logs.iter().rev().take(4){ui.small(line);}
   ui.add_space(4.0);ui.small("Hexium Launcher · Community revival client bootstrapper");
  });
 }
}
