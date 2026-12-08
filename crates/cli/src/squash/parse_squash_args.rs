//! The words of `ccwuji squash` after its globals, read into the zone it squashes, the caller's message and the
//! part of the zone named by --fix or --without.

use land::SquashPart;

use super::SquashArgs;
use crate::config::Config;
use crate::landing::known_zone;

/// The options squash reads; any other word, dashed or not, is a plain word.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opt {
    Message,
    Fix,
    Without,
}

impl Opt {
    fn name(self) -> &'static str {
        match self {
            Opt::Message => "--message",
            Opt::Fix => "--fix",
            Opt::Without => "--without",
        }
    }
}

/// One zone word, a zone the config names; at most one `--message <text>`; at most one `--fix <request>`, or
/// `--without <request>` once or more, never both; each before or after the zone, in the `--name=<word>` form too.
/// The word after an option is taken as given, dashed or not; texts and request names are kept as given. The Err
/// is the reason, the first in line order: an option with no word after it; a second --message, or a text empty
/// or only whitespace; a second --fix, or --fix with --without; a request name empty or only whitespace; a second
/// plain word (named); then no zone word, or known_zone's reason for a zone the config does not name.
pub fn parse_squash_args(rest: &[String], config: &Config) -> Result<SquashArgs, String> {
    let mut zone: Option<&String> = None;
    let mut message: Option<String> = None;
    let mut part: Option<SquashPart> = None;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match option(word, &mut words)? {
            Some((Opt::Message, text)) => add_message(&mut message, text)?,
            Some((opt, request)) => add_part(&mut part, opt, request)?,
            None if zone.is_some() => return Err(format!("unexpected word {word:?} after the zone")),
            None => zone = Some(word),
        }
    }
    let Some(zone) = zone else {
        return Err("squash needs a zone".to_string());
    };
    known_zone(zone, config)?;
    Ok(SquashArgs { zone: zone.clone(), message, part })
}

/// The option a word names and the word it carries, from `--name=<word>` or `--name <word>`; None for a plain word.
fn option<'a>(
    word: &'a str,
    words: &mut impl Iterator<Item = &'a String>,
) -> Result<Option<(Opt, &'a str)>, String> {
    for opt in [Opt::Message, Opt::Fix, Opt::Without] {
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

fn add_part(part: &mut Option<SquashPart>, opt: Opt, request: &str) -> Result<(), String> {
    match (&*part, opt) {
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
