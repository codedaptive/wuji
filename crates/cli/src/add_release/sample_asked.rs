use verbs::args::UsageError;

pub(crate) fn sample_asked(argv: &[String]) -> Option<Result<String, UsageError>> {
    let before = argv.iter().position(|word| word == "--").map_or(argv, |end| &argv[..end]);
    let verb = verb_index(before)?;
    let flag = before.iter().position(|word| word == "--sample")?;
    if before[verb] != "add-release" {
        return None;
    }
    let name = Some(flag + 1).filter(|&at| at != verb && argv.get(at).is_some_and(|word| !word.starts_with("--")));
    let other = argv.iter().enumerate().find(|&(at, _)| at != verb && at != flag && Some(at) != name);
    let fail = |reason: String| Err(UsageError { verb: Some("add-release".to_string()), reason, json: false });
    Some(match (other, name.map(|at| argv[at].as_str())) {
        (Some((_, word)), _) => fail(format!("--sample takes no other word, and {word:?} was given")),
        (None, None) => fail("--sample needs a sample name: develop-candidate or develop-only".to_string()),
        (None, Some(name @ ("develop-candidate" | "develop-only"))) => Ok(name.to_string()),
        (None, Some(name)) => {
            fail(format!("{name:?} is not a sample; the samples are develop-candidate and develop-only"))
        }
    })
}

fn verb_index(words: &[String]) -> Option<usize> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        match word.as_str() {
            "--json" => at += 1,
            "--key" | "--actor" => at += 2,
            _ if word.starts_with("--key=") || word.starts_with("--actor=") => at += 1,
            _ => return Some(at),
        }
    }
    None
}
