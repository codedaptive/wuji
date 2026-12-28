use super::{sub_verb_reader, ParsedArgs};
use verbs::args::{find_verb, UsageError};

pub fn parse_args(argv: &[String]) -> Result<ParsedArgs, UsageError> {
    let mut read = Read::default();
    let mut words = argv.iter();
    while let Some(word) = words.next() {
        if word == "--" {
            read.dash_dash = Some(read.rest.len());
            read.rest.extend(words.cloned());
            break;
        }
        let failed = match word.as_str() {
            "--json" if read.json => Some("--json is given twice".to_string()),
            "--json" => {
                read.json = true;
                None
            }
            "--key" => take(&mut read.key, "--key", words.next().map(String::as_str)),
            "--actor" => take(&mut read.actor, "--actor", words.next().map(String::as_str)),
            _ => match (word.strip_prefix("--key="), word.strip_prefix("--actor=")) {
                (Some(value), _) => take(&mut read.key, "--key", Some(value)),
                (_, Some(value)) => take(&mut read.actor, "--actor", Some(value)),
                _ if read.verb.is_none() => {
                    read.verb = Some(word.clone());
                    None
                }
                _ => {
                    read.rest.push(word.clone());
                    None
                }
            },
        };
        if read.error.is_none() {
            read.error = failed;
        }
    }
    finish(read)
}

#[derive(Default)]
struct Read {
    verb: Option<String>,
    rest: Vec<String>,
    dash_dash: Option<usize>,
    json: bool,
    key: Option<String>,
    actor: Option<String>,
    error: Option<String>,
}

fn take(slot: &mut Option<String>, flag: &str, value: Option<&str>) -> Option<String> {
    match value {
        None => Some(format!("{flag} needs a value")),
        Some("") => Some(format!("{flag} needs a non-empty value")),
        Some(_) if slot.is_some() => Some(format!("{flag} is given twice")),
        Some(value) => {
            *slot = Some(value.to_string());
            None
        }
    }
}

fn finish(read: Read) -> Result<ParsedArgs, UsageError> {
    let fail = |reason: String| UsageError { verb: read.verb.clone(), reason, json: read.json };
    if let Some(reason) = read.error.clone() {
        return Err(fail(reason));
    }
    let Some(name) = read.verb.as_deref() else {
        return Err(fail("no verb given".to_string()));
    };
    let Some(verb) = find_verb(name) else {
        return Err(fail(format!("unknown verb {name:?}")));
    };
    if let Some(reason) = sub_verb_reader(name).and_then(|refusal| refusal(&read.rest)) {
        return Err(fail(reason));
    }
    Ok(ParsedArgs {
        verb,
        rest: read.rest,
        dash_dash: read.dash_dash,
        json: read.json,
        key: read.key,
        actor: read.actor,
    })
}
