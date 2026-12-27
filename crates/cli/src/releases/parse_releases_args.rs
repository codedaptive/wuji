pub(crate) fn parse_releases_args(rest: &[String]) -> Result<(), String> {
    match rest.first() {
        Some(word) => Err(format!("unexpected word {word:?}")),
        None => Ok(()),
    }
}
