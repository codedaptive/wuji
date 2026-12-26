pub(crate) fn partner_label(zone: &str, request: Option<&str>) -> String {
    match request {
        Some(request) => format!("{zone}/{request}"),
        None => zone.to_string(),
    }
}
