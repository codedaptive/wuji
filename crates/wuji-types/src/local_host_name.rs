pub(crate) fn local_host_name(host: &str) -> &str {
    let name = host.strip_suffix('.').unwrap_or(host);
    match name.split_once('.') {
        Some((label, suffix)) if !label.is_empty() && suffix.eq_ignore_ascii_case("local") => label,
        _ => name,
    }
}
