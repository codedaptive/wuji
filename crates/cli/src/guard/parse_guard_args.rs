use super::GuardArgs;
use crate::args::{guard_sub_verb, GuardSub};

const CONFLICT: &str = "--protect-none is refused with --protect";

pub fn parse_guard_args(rest: &[String]) -> Result<GuardArgs, String> {
    let mut args = GuardArgs { command: guard_sub_verb(rest)?, chain: None, protect: None };
    let mut words = rest.iter().skip(1);
    while let Some(word) = words.next() {
        match (args.command, word.as_str()) {
            (GuardSub::Install, "--chain") => {
                if args.chain.replace(value(word, words.next())?).is_some() {
                    return Err("--chain is given twice".into());
                }
            }
            (GuardSub::Install, "--protect") => add_name(&mut args.protect, value(word, words.next())?)?,
            (GuardSub::Install, "--protect-none") => match args.protect.replace(Vec::new()) {
                Some(names) if names.is_empty() => return Err("--protect-none is given twice".into()),
                Some(_) => return Err(CONFLICT.into()),
                None => {}
            },
            _ => return Err(format!("unexpected word {word:?} in guard {}", rest[0])),
        }
    }
    Ok(args)
}

fn value(flag: &str, word: Option<&String>) -> Result<String, String> {
    match word {
        None => Err(format!("{flag} needs a value")),
        Some(s) if s.is_empty() => Err(format!("{flag} needs a non-empty value")),
        Some(s) => Ok(s.clone()),
    }
}

fn add_name(protect: &mut Option<Vec<String>>, name: String) -> Result<(), String> {
    match protect {
        None => *protect = Some(vec![name]),
        Some(names) if names.is_empty() => return Err(CONFLICT.into()),
        Some(names) if !names.contains(&name) => names.push(name),
        Some(_) => {}
    }
    Ok(())
}
