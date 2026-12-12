pub(super) fn parse_promote_args(rest: &[String]) -> Result<(String, String), String> {
    if let Some(word) = rest.iter().find(|word| word.starts_with('-')) {
        return Err(format!("unexpected word {word:?}"));
    }
    match rest {
        [branch, commit] => Ok((branch.clone(), commit.clone())),
        [_, _, word, ..] => Err(format!("unexpected word {word:?} after the commit")),
        _ => Err("promote needs <branch> and <commit>".into()),
    }
}
