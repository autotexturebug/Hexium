#[derive(Clone, Debug)]
pub struct LaunchRequest {
    pub place_id: String,
    pub ticket: String,
    pub year: String,
    pub job_id: String,
}
impl Default for LaunchRequest { fn default() -> Self { Self { place_id:String::new(), ticket:String::new(), year:"2020".into(), job_id:String::new() } } }
impl LaunchRequest {
    pub fn parse(input: &str) -> Self {
        let mut out = Self { year: "2020".into(), ..Default::default() };
        let raw = input.strip_prefix("hexium://").or_else(|| input.strip_prefix("HEXIUM://"))
            .or_else(|| input.strip_prefix("bbclient://")).or_else(|| input.strip_prefix("BBCLIENT://")).unwrap_or(input);
        let decoded = urlencoding::decode(raw).map(|v| v.into_owned()).unwrap_or_else(|_| raw.to_string());
        let query = decoded.split_once('?').map(|(_, q)| q).unwrap_or(&decoded);
        if query.contains('=') || query.contains('&') {
            for pair in query.split('&') {
                let Some((k,v)) = pair.split_once('=') else { continue };
                match k.trim().to_ascii_lowercase().as_str() {
                    "place" | "placeid" => out.place_id = v.trim().into(),
                    "ticket" => out.ticket = v.trim().into(),
                    "year" => out.year = v.trim().into(),
                    "jobid" | "gameid" | "guid" => out.job_id = v.trim().into(),
                    _ => {}
                }
            }
        } else {
            let parts: Vec<_> = decoded.split('+').collect();
            if let Some(v) = parts.first() { out.place_id = v.trim().into(); }
            if let Some(v) = parts.get(1) { out.ticket = v.trim().into(); }
            if let Some(v) = parts.get(2) { out.year = v.trim().into(); }
            if let Some(v) = parts.get(3) { out.job_id = v.trim().into(); }
        }
        out
    }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn parses_query_uri() { let r=LaunchRequest::parse("hexium://?placeId=123&ticket=abc&year=2021&jobId=xyz"); assert_eq!(r.place_id,"123"); assert_eq!(r.year,"2021"); assert_eq!(r.job_id,"xyz"); }
    #[test] fn parses_legacy_plus_uri() { let r=LaunchRequest::parse("bbclient://123+abc+2018+server"); assert_eq!(r.ticket,"abc"); assert_eq!(r.year,"2018"); }
}

#[cfg(windows)]
pub fn register_windows() -> anyhow::Result<()> {
    use std::process::Command;
    let exe = std::env::current_exe()?;
    for scheme in ["hexium", "bbclient"] {
        let key = format!("HKCU\\Software\\Classes\\{scheme}");
        let description = format!("URL:{scheme} Protocol");
        let command = format!("\"{}\" \"%1\"", exe.display());
        let status = Command::new("reg.exe").arg("add").arg(&key).arg("/ve").arg("/d").arg(description).arg("/f").status()?;
        if !status.success() { anyhow::bail!("Could not register {scheme} URI scheme"); }
        let _ = Command::new("reg.exe").arg("add").arg(&key).arg("/v").arg("URL Protocol").arg("/d").arg("").arg("/f").status()?;
        let sub = format!("{key}\\shell\\open\\command");
        let status = Command::new("reg.exe").arg("add").arg(&sub).arg("/ve").arg("/d").arg(command).arg("/f").status()?;
        if !status.success() { anyhow::bail!("Could not register {scheme} launch command"); }
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn register_windows() -> anyhow::Result<()> { Ok(()) }
