use crate::evidence::EvidenceRecord;
use std::fmt::Write;
use wuji_types::write_json_string;

pub(crate) fn encode_evidence_record(record: &EvidenceRecord) -> String {
    let mut out = String::from("{\"name\":");
    write_json_string(&mut out, &record.name);
    for (key, value) in [
        ("commit", record.commit.as_str()),
        ("tree", record.tree.as_str()),
        ("actor", record.actor.as_str()),
        ("time", record.time.as_str()),
        ("detail", record.detail.as_str()),
    ] {
        let _ = write!(out, ",\"{key}\":");
        write_json_string(&mut out, value);
    }
    out.push_str(",\"file\":");
    match &record.file {
        Some(file) => {
            out.push_str("{\"name\":");
            write_json_string(&mut out, &file.name);
            let _ = write!(out, ",\"size\":{}}}", file.size);
        }
        None => out.push_str("null"),
    }
    out.push_str("}\n");
    out
}
