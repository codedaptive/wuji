use crate::config::Config;
use crate::landing::known_zone;

pub fn parse_withdraw_args(rest: &[String], config: &Config) -> Result<(String, Option<String>), String> {
    let mut zone: Option<&String> = None;
    let mut request: Option<String> = None;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let value = match word.strip_prefix("--only") {
            Some("") => Some(words.next().map(String::as_str)),
            Some(tail) => tail.strip_prefix('=').map(Some),
            None => None,
        };
        match (value, zone) {
            (Some(_), _) if request.is_some() => return Err("--only is given twice".to_string()),
            (Some(Some(name)), _) if !name.trim().is_empty() => request = Some(name.to_string()),
            (Some(_), _) => return Err("--only needs a request name".to_string()),
            (None, None) => zone = Some(word),
            (None, Some(_)) => return Err(format!("unexpected word {word:?} after the zone")),
        }
    }
    let Some(zone) = zone else {
        return Err("withdraw needs a zone".to_string());
    };
    known_zone(zone, config)?;
    Ok((zone.clone(), request))
}
