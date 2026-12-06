use serde_json::{json, Value};
use std::{fs::OpenOptions, io::{Read, Write}, path::PathBuf, thread, time::{Duration, SystemTime, UNIX_EPOCH}};

const CLIENT_ID: &str = "1526299837056815226";

pub fn start(pid:u32,place_id:&str,site:&str,root:PathBuf){
    let place=place_id.to_owned();let site=site.to_owned();
    thread::spawn(move||{
        let game=fetch_game_name(&site,&place,&root);
        crate::launcher::write_log(&root,&format!("Discord Rich Presence game name: {game}"));
        run_loop(pid,&place,&game,&site,&root);
    });
}

fn fetch_game_name(site:&str,place:&str,root:&std::path::Path)->String{
    if place.trim().is_empty(){return "Hexium".into();}
    let result=(||->anyhow::Result<String>{let response=crate::config::http_client(Duration::from_secs(5),"HexiumLauncher")?.get(format!("{}/apisite/games/v1/games/multiget-place-details?placeIds={}",site.trim_end_matches('/'),url::form_urlencoded::byte_serialize(place.as_bytes()).collect::<String>())).send()?.error_for_status()?.json::<Value>()?;Ok(response.as_array().and_then(|a|a.first()).and_then(|v|v.get("name")).and_then(Value::as_str).filter(|v|!v.trim().is_empty()).unwrap_or("Hexium").to_owned())})();
    match result{Ok(name)=>name,Err(error)=>{crate::launcher::write_log(root,&format!("Discord RPC could not resolve the game name: {error}"));"Hexium".into()}}
}

fn run_loop(pid:u32,place:&str,game:&str,site:&str,root:&std::path::Path){
    let start=SystemTime::now().duration_since(UNIX_EPOCH).map(|v|v.as_secs()).unwrap_or(0);
    let large=if place.is_empty(){format!("{}/textures/DeveloperFramework/NewHexium_Discord_1.webp",site.trim_end_matches('/'))}else{format!("{}/Thumbs/GameIcon.ashx?assetId={}&x=512&y=512&format=png",site.trim_end_matches('/'),url::form_urlencoded::byte_serialize(place.as_bytes()).collect::<String>())};
    let small=format!("{}/textures/DeveloperFramework/NewHexium_Discord_1.webp",site.trim_end_matches('/'));
    while process_alive(pid){
        let mut pipe=None;
        for index in 0..10 {
            let path=format!(r"\\.\pipe\discord-ipc-{index}");
            if let Ok(mut stream)=OpenOptions::new().read(true).write(true).open(path){
                let hello=json!({"v":1,"client_id":CLIENT_ID});
                if write_packet(&mut stream,0,&hello).is_ok() && read_packet(&mut stream).is_ok(){pipe=Some(stream);break;}
            }
        }
        let Some(mut stream)=pipe else{thread::sleep(Duration::from_secs(10));continue;};
        let activity=json!({"cmd":"SET_ACTIVITY","args":{"pid":pid,"activity":{"details":game,"state":"Playing Hexium","timestamps":{"start":start},"assets":{"large_image":large,"large_text":game,"small_image":small,"small_text":"Hexium"},"buttons":[{"label":"Visit Revival","url":"https://hexium.wtf"}]}},"nonce":format!("{start}-{pid}")});
        if write_packet(&mut stream,1,&activity).is_err(){thread::sleep(Duration::from_secs(5));continue;}
        crate::launcher::write_log(root,"Discord Rich Presence connected");
        let mut connected=true;
        let mut last_refresh=std::time::Instant::now();
        while process_alive(pid){
            thread::sleep(Duration::from_secs(2));
            if last_refresh.elapsed()>=Duration::from_secs(15){
                if write_packet(&mut stream,1,&activity).is_err(){connected=false;break;}
                last_refresh=std::time::Instant::now();
            }
        }
        if !process_alive(pid){
            let clear=json!({"cmd":"SET_ACTIVITY","args":{"pid":pid,"activity":null},"nonce":format!("clear-{pid}")});let _=write_packet(&mut stream,1,&clear);
            break;
        }
        if !connected{thread::sleep(Duration::from_secs(5));continue;}
    }
}

fn write_packet(stream:&mut std::fs::File,opcode:u32,payload:&Value)->std::io::Result<()>{
    let body=serde_json::to_vec(payload).map_err(std::io::Error::other)?;
    stream.write_all(&opcode.to_le_bytes())?;stream.write_all(&(body.len() as u32).to_le_bytes())?;stream.write_all(&body)?;stream.flush()
}
fn read_packet(stream:&mut std::fs::File)->std::io::Result<Value>{let mut header=[0u8;8];stream.read_exact(&mut header)?;let size=u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;if size>1024*1024{return Err(std::io::Error::other("Discord IPC response was too large"));}let mut body=vec![0;size];stream.read_exact(&mut body)?;serde_json::from_slice(&body).map_err(std::io::Error::other)}

#[cfg(windows)] fn process_alive(pid:u32)->bool{use std::ffi::c_void;#[link(name="kernel32")]extern "system"{fn OpenProcess(a:u32,i:i32,p:u32)->*mut c_void;fn WaitForSingleObject(h:*mut c_void,t:u32)->u32;fn CloseHandle(h:*mut c_void)->i32;}unsafe{let h=OpenProcess(0x00100000,0,pid);if h.is_null(){return false;}let alive=WaitForSingleObject(h,0)==0x00000102;CloseHandle(h);alive}}
#[cfg(not(windows))] fn process_alive(_pid:u32)->bool{false}
