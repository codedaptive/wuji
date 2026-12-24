use crate::evidence::{is_evidence_name, EvidenceAttachment, EvidenceRecord};
use wuji_types::{parse_json, JsonError, JsonValue, Oid};

const KEYS: [&str; 7] = ["name", "commit", "tree", "actor", "time", "detail", "file"];

pub(crate) fn decode_evidence_record(text: &str) -> Result<EvidenceRecord, String> {
    let value = parse_json(text).map_err(|error| match error {
        JsonError::EndOfInput => "evidence.json ends before its value is complete".to_string(),
        JsonError::Invalid(why) => format!("evidence.json is not JSON: {why}"),
    })?;
    let [name, commit, tree, actor, time, detail, file] = fields(value, KEYS, "the record")?;
    let name = string(name, "name")?;
    if !is_evidence_name(&name) {
        return Err(format!("the record's name {name:?} is not an evidence name"));
    }
    Ok(EvidenceRecord {
        name,
        commit: oid(commit, "commit")?,
        tree: oid(tree, "tree")?,
        actor: string(actor, "actor")?,
        time: string(time, "time")?,
        detail: string(detail, "detail")?,
        file: attachment(file)?,
    })
}

fn fields<const N: usize>(value: JsonValue, keys: [&str; N], what: &str) -> Result<[Option<JsonValue>; N], String> {
    let JsonValue::Object(pairs) = value else {
        return Err(format!("{what} is not a JSON object"));
    };
    let mut slots: [Option<JsonValue>; N] = std::array::from_fn(|_| None);
    for (key, item) in pairs {
        let Some(index) = keys.iter().position(|k| *k == key) else {
            return Err(format!("{what} has unknown key {key:?}"));
        };
        if slots[index].replace(item).is_some() {
            return Err(format!("{what} has key {key:?} twice"));
        }
    }
    Ok(slots)
}

fn string(slot: Option<JsonValue>, key: &str) -> Result<String, String> {
    match slot {
        Some(JsonValue::String(text)) => Ok(text),
        Some(_) => Err(format!("{key} is not a string")),
        None => Err(format!("{key} is missing")),
    }
}

fn oid(slot: Option<JsonValue>, key: &str) -> Result<Oid, String> {
    Oid::parse(&string(slot, key)?).map_err(|error| format!("{key}: {}", error.stderr))
}

fn attachment(slot: Option<JsonValue>) -> Result<Option<EvidenceAttachment>, String> {
    match slot {
        Some(JsonValue::Null) => Ok(None),
        Some(value @ JsonValue::Object(_)) => {
            let [name, size] = fields(value, ["name", "size"], "file")?;
            let size = match size {
                Some(JsonValue::Number(size)) => size,
                Some(_) => return Err("file.size is not a number".to_string()),
                None => return Err("file.size is missing".to_string()),
            };
            Ok(Some(EvidenceAttachment { name: string(name, "file.name")?, size }))
        }
        Some(_) => Err("file is neither null nor an object".to_string()),
        None => Err("file is missing".to_string()),
    }
}
