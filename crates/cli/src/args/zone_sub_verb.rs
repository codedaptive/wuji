pub fn zone_sub_verb(rest: &[String]) -> Result<(), String> {
    match rest.first().map(String::as_str) {
        None => Err("zone needs a sub-verb: set".to_string()),
        Some("set") => Ok(()),
        Some(other) => Err(format!("unknown zone sub-verb {other:?}")),
    }
}
