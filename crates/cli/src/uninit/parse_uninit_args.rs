pub fn parse_uninit_args(rest: &[String], dash_dash: Option<usize>) -> Result<(), String> {
    match (dash_dash, rest.first()) {
        (Some(_), _) => Err("uninit takes no `--`".into()),
        (None, Some(word)) => Err(format!("unexpected word {word:?}")),
        (None, None) => Ok(()),
    }
}
