use anyhow::{bail, Result};
use url::form_urlencoded;

#[derive(Debug, Clone, Default)]
pub struct JoinRequest {
    pub place_id: String,
    pub ticket: String,
    pub year: String,
    pub job_id: String,
}

pub fn parse_uri(input: &str) -> Result<JoinRequest> {
    let mut result = JoinRequest { year: "2020".into(), ..Default::default() };
    if input.trim().is_empty() { return Ok(result); }
    let raw = input.trim();
    let raw = ["hexium://", "bbclient://"].iter()
        .find_map(|prefix| raw.get(..prefix.len()).filter(|s| s.eq_ignore_ascii_case(prefix)).map(|_| &raw[prefix.len()..]))
        .unwrap_or(raw);
    let query = raw.split_once('?').map(|(_, q)| q).unwrap_or(raw);
    if query.contains('=') || query.contains('&') {
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            match key.to_ascii_lowercase().as_str() {
                "place" | "placeid" => result.place_id = value.into_owned(),
                "ticket" => result.ticket = value.into_owned(),
                "year" => result.year = value.into_owned(),
                "jobid" | "gameid" | "guid" => result.job_id = value.into_owned(),
                _ => {}
            }
        }
    } else {
        let parts: Vec<_> = query.split('+').filter(|s| !s.is_empty()).collect();
        if let Some(v) = parts.first() { result.place_id = (*v).into(); }
        if let Some(v) = parts.get(1) { result.ticket = (*v).into(); }
        if let Some(v) = parts.get(2) { result.year = (*v).into(); }
        if let Some(v) = parts.get(3) { result.job_id = (*v).into(); }
    }
    if !result.place_id.is_empty() && !result.place_id.chars().all(|c| c.is_ascii_digit()) {
        bail!("The game link contains an invalid place ID.");
    }
    if !matches!(result.year.as_str(), "2015" | "2016" | "2018" | "2020" | "2021") {
        result.year = "2020".into();
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_query_uri() {
        let p = parse_uri("hexium://join?placeId=123&ticket=abc&year=2020&jobId=xyz").unwrap();
        assert_eq!(p.place_id, "123"); assert_eq!(p.ticket, "abc"); assert_eq!(p.job_id, "xyz");
    }
    #[test] fn parses_legacy_uri() {
        let p = parse_uri("bbclient://123+abc+2018+server").unwrap();
        assert_eq!(p.year, "2018"); assert_eq!(p.job_id, "server");
    }
}
