use wuji_types::Oid;

pub fn evidence_prefix(commit: &Oid) -> String {
    format!("refs/wuji/evidence/{commit}/")
}
