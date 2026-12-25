use wuji_types::SquashPart;

use super::SquashArgs;
use verbs::config::Config;
use crate::landing::known_zone;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Opt {
    Message,
    Fix,
    Without,
    Only,
}

impl Opt {
    fn name(self) -> &'static str {
        match self {
            Opt::Message => "--message",
            Opt::Fix => "--fix",
            Opt::Without => "--without",
            Opt::Only => "--only",
        }
    }
}

pub fn parse_squash_args(rest: &[String], config: &Config) -> Result<SquashArgs, String> {
    let mut zone: Option<&String> = None;
    let mut message: Option<String> = None;
    let mut part: Option<SquashPart> = None;
    let mut only: Option<String> = None;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match option(word, &mut words)? {
            Some((Opt::Message, text)) => add_message(&mut message, text)?,
            Some((Opt::Only, request)) => add_only(&mut only, part.as_ref(), request)?,
            Some((opt, request)) => add_part(&mut part, only.is_some(), opt, request)?,
            None if zone.is_some() => return Err(format!("unexpected word {word:?} after the zone")),
            None => zone = Some(word),
        }
    }
    let Some(zone) = zone else {
        return Err("squash needs a zone".to_string());
    };
    known_zone(zone, config)?;
    Ok(SquashArgs { zone: zone.clone(), message, part, only })
}

fn option<'a>(
    word: &'a str,
    words: &mut impl Iterator<Item = &'a String>,
) -> Result<Option<(Opt, &'a str)>, String> {
    for opt in [Opt::Message, Opt::Fix, Opt::Without, Opt::Only] {
        if let Some(text) = word.strip_prefix(opt.name()).and_then(|tail| tail.strip_prefix('=')) {
            return Ok(Some((opt, text)));
        }
        if word == opt.name() {
            return match words.next() {
                Some(text) => Ok(Some((opt, text))),
                None if opt == Opt::Message => Err("--message needs a text".to_string()),
                None => Err(format!("{} needs a request name", opt.name())),
            };
        }
    }
    Ok(None)
}

fn add_message(message: &mut Option<String>, text: &str) -> Result<(), String> {
    if message.is_some() {
        return Err("--message is given twice".to_string());
    }
    if text.trim().is_empty() {
        return Err("--message needs a text that is not empty or only whitespace".to_string());
    }
    *message = Some(text.to_string());
    Ok(())
}

fn add_only(only: &mut Option<String>, part: Option<&SquashPart>, request: &str) -> Result<(), String> {
    match (&*only, part) {
        (Some(_), _) => return Err("--only is given twice".to_string()),
        (None, Some(SquashPart::Fix { .. })) => return Err("--only and --fix are given together".to_string()),
        (None, Some(SquashPart::Without { .. })) => return Err("--only and --without are given together".to_string()),
        (None, None) => {}
    }
    if request.trim().is_empty() {
        return Err("--only needs a request name".to_string());
    }
    *only = Some(request.to_string());
    Ok(())
}

fn add_part(part: &mut Option<SquashPart>, only: bool, opt: Opt, request: &str) -> Result<(), String> {
    match (&*part, opt) {
        _ if only => return Err(format!("--only and {} are given together", opt.name())),
        (Some(SquashPart::Fix { .. }), Opt::Fix) => return Err("--fix is given twice".to_string()),
        (Some(SquashPart::Fix { .. }), _) | (Some(SquashPart::Without { .. }), Opt::Fix) => {
            return Err("--fix and --without are given together".to_string());
        }
        _ => {}
    }
    if request.trim().is_empty() {
        return Err(format!("{} needs a request name", opt.name()));
    }
    match (part, opt) {
        (Some(SquashPart::Without { requests }), _) => requests.push(request.to_string()),
        (part, Opt::Fix) => *part = Some(SquashPart::Fix { request: request.to_string() }),
        (part, _) => *part = Some(SquashPart::Without { requests: vec![request.to_string()] }),
    }
    Ok(())
}
