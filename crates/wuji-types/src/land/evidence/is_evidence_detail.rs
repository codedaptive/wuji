pub fn is_evidence_detail(detail: &str) -> bool {
    !detail.contains(['\n', '\r'])
}
