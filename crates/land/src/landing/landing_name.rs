pub(crate) fn landing_name(zone: &str, request: Option<&str>) -> String {
    match request {
        Some(request) => format!("{zone}/{request}"),
        None => zone.to_string(),
    }
}
