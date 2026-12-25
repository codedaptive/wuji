pub(crate) fn ref_pattern_matches(pattern: &str, refname: &str) -> bool {
    wuji_types::wildmatch(format!("*/{pattern}").as_bytes(), format!("/{refname}").as_bytes(), false)
}
