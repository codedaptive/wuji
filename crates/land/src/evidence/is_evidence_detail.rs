//! is_evidence_detail: the evidence detail rule. is_evidence_detail_tests covers it.

/// True when `detail` holds no line break: no `\n` and no `\r`.
pub fn is_evidence_detail(detail: &str) -> bool {
    !detail.contains(['\n', '\r'])
}
