//! Discord IPC integration is isolated here. The original C# launcher implements
//! Discord's local IPC framing and presence loop; the Rust port is intentionally
//! kept separate so it can be added without coupling it to the launcher UI.
use anyhow::{bail,Result};
pub const CLIENT_ID:&str="1526299837056815226";
pub fn set_presence(_place_id:&str,_game_name:&str)->Result<()> { bail!("Discord Rich Presence is not yet ported in this Rust build") }
