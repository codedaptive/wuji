use crate::evidence::evidence_prefix;
use wuji_types::Oid;

pub fn evidence_refname(commit: &Oid, name: &str) -> String {
    format!("{}{name}", evidence_prefix(commit))
}
