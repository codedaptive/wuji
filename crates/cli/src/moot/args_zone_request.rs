//! args_zone_request: the zone and request a verb names in its own arguments, for a MOOT record run outside a
//! folder (SPEC-cli 01, "The MOOT-aware mode": "from the folder record, else from the verb's arguments").

/// From `rest` (ParsedArgs.rest: the words after the verb, globals taken out): for squash, withdraw, overlap and
/// after-publish, the first word is the zone when it does not start with "-"; for stats, the word after `--zone`;
/// for squash, the word after `--fix` is the request; for folder, `zone <zone> ...` gives the zone and
/// `request <zone> <request> ...` both. Any other verb or form gives (None, None).
pub fn args_zone_request(verb: &str, rest: &[String]) -> (Option<String>, Option<String>) {
    let word = |index: usize| rest.get(index).cloned();
    match verb {
        "squash" => (first_zone(rest), after(rest, "--fix")),
        "withdraw" | "overlap" | "after-publish" => (first_zone(rest), None),
        "stats" => (after(rest, "--zone"), None),
        "folder" => match rest.first().map(String::as_str) {
            Some("zone") => (word(1), None),
            Some("request") => (word(1), word(2)),
            _ => (None, None),
        },
        _ => (None, None),
    }
}

fn first_zone(rest: &[String]) -> Option<String> {
    rest.first().filter(|word| !word.starts_with('-')).cloned()
}

/// The word after the first `flag`.
fn after(rest: &[String], flag: &str) -> Option<String> {
    rest.iter().skip_while(|word| *word != flag).nth(1).cloned()
}
