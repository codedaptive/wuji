use wuji_types::{Oid, EVIDENCE_PREFIX};

pub fn evidence_prefix(commit: &Oid) -> String {
    format!("{EVIDENCE_PREFIX}{commit}/")
}
