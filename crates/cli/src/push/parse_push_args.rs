use verbs::args::dash_led;
use verbs::context::branch_short_name;

pub fn parse_push_args(rest: &[String]) -> Result<(String, Option<String>), String> {
    let mut branch = None;
    let mut remote = None;
    let mut words = rest.iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "--remote" if remote.is_some() => return Err("--remote is given twice".into()),
            "--remote" => {
                let Some(name) = words.next().filter(|name| !name.is_empty() && !dash_led(name)) else {
                    return Err("--remote needs a name".into());
                };
                remote = Some(name.to_string());
            }
            _ if word.starts_with('-') || branch.is_some() => return Err(format!("unexpected word {word:?}")),
            _ => branch = Some(branch_short_name(word)),
        }
    }
    match branch {
        None | Some("") => Err("push needs a branch".into()),
        Some(name) => Ok((name.to_string(), remote)),
    }
}
