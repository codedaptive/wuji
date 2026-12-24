use super::{EvidenceRule, HotfixRule};
use wuji_types::{parse_json, JsonError, JsonValue};

pub fn decode_evidence_rule(text: &str) -> Result<(Option<EvidenceRule>, Option<HotfixRule>), String> {
    let config = parse_json(text).map_err(|error| match error {
        JsonError::EndOfInput => "the text ends before the config is complete".to_string(),
        JsonError::Invalid(reason) => reason,
    })?;
    let JsonValue::Object(members) = config else {
        return Err("config is not an object".into());
    };
    let mut evidence = members.into_iter().filter(|(key, _)| key == "evidence");
    let Some((_, value)) = evidence.next() else {
        return Ok((None, None));
    };
    if evidence.next().is_some() {
        return Err("key \"evidence\" appears twice in config".into());
    }
    let [land, publish, hotfix] = fields(value)?;
    let rule = EvidenceRule {
        land: strings(land, "evidence.land")?,
        publish: strings(publish, "evidence.publish")?,
    };
    let hotfix = match hotfix {
        None => None,
        slot => Some(HotfixRule { names: strings(slot, "evidence.hotfix")? }),
    };
    Ok((Some(rule), hotfix))
}

fn fields(value: JsonValue) -> Result<[Option<JsonValue>; 3], String> {
    let JsonValue::Object(members) = value else {
        return Err("evidence is not an object".into());
    };
    let mut slots = [None, None, None];
    for (key, value) in members {
        let index = match key.as_str() {
            "land" => 0,
            "publish" => 1,
            "hotfix" => 2,
            _ => return Err(format!("unknown key {key:?} in evidence")),
        };
        if slots[index].replace(value).is_some() {
            return Err(format!("key {key:?} appears twice in evidence"));
        }
    }
    Ok(slots)
}

fn strings(slot: Option<JsonValue>, key: &str) -> Result<Vec<String>, String> {
    let items = match slot {
        Some(JsonValue::Array(items)) => items,
        Some(_) => return Err(format!("{key} is not an array of strings")),
        None => return Err(format!("missing key {key:?}")),
    };
    items.into_iter().enumerate().map(|(index, item)| match item {
        JsonValue::String(name) => Ok(name),
        _ => Err(format!("{key} item {index} is not a string")),
    }).collect()
}
