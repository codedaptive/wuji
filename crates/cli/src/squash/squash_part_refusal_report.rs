//! The report of a `ccwuji squash --fix` or `--without` that land's squash_part_with_commit_hooks_settling answered
//! without moving anything: a refusal (exit 3) or a reorder that conflicted (exit 1).

use std::path::PathBuf;

use land::{SquashPart, SquashPartAnswer};
use wuji_types::Oid;

use crate::landing::landing_refusal;
use crate::report::{failure_report, next_word, ExitCode, OutValue, Report};

const VERB: &str = "squash";

/// Every refusal is exit 3, outcome "refused", no fields, its last line "nothing was moved":
/// - NotJoined: no zone commit carries the request. Fix: next `ccwuji join` in that request's folder, then repeat;
///   Without: next names a request joined to the zone since origin, then repeat.
/// - NoSquashOut, SourceNotInZone, MergeInZone, ReorderMismatch: each names what it found; next `ccwuji squash
///   <zone>`, the whole zone.
/// - Landing: the squash is the landing in flight; next publish or back out first, then repeat.
///
/// ReorderConflicted is exit 1 "conflict", owner the zone, naming the commit, its request and each file on its own
/// line; fields zone, commit, request (null without one), files and zone_move (null). Next `ccwuji squash <zone>`,
/// or for --without with a request, the same --without line holding that request back too.
/// Every zone and request a next puts into a `ccwuji squash` command goes in through report::next_word (one shell
/// word in plain, raw in --json); names in prose stay raw.
/// Squashed and Reordered are squashes, not refusals: failure_report (exit 5) says so.
pub fn squash_part_refusal_report(zone: &str, part: &SquashPart, answer: &SquashPartAnswer) -> Report {
    let refused = |line: String, owner: &str, next: String| {
        landing_refusal(VERB, vec![line, "nothing was moved".to_string()], owner, next)
    };
    let whole = || format!("ccwuji squash {} --actor <name>", next_word(zone));
    match answer {
        SquashPartAnswer::Squashed(_) | SquashPartAnswer::Reordered { .. } => {
            failure_report(VERB, "a squash's answer, not a refusal, reached the refusal report")
        }
        SquashPartAnswer::NotJoined { request } => match part {
            SquashPart::Fix { .. } => refused(
                format!("no commit of zone {zone} carries request {request}: the fix has not joined the zone"),
                &format!("request {request}"),
                format!("ccwuji join in request {request}'s folder, then repeat the same command"),
            ),
            SquashPart::Without { .. } => refused(
                format!("no commit of zone {zone} carries request {request}, so it cannot be held back"),
                "the --without names",
                format!("name a request joined to zone {zone} since origin, then repeat the same command"),
            ),
        },
        SquashPartAnswer::NoSquashOut => refused(
            format!("zone {zone} has no squash out to fold the fix into: none, or the one there is published"),
            "the squash ref",
            whole(),
        ),
        SquashPartAnswer::Landing { commit, change_id } => refused(
            format!(
                "squash {commit} of zone {zone} is the landing in flight (change {change_id}), so it cannot be \
                 squashed again"
            ),
            "the landing in flight",
            "ccwuji publish --actor <name> or ccwuji back-out --actor <name>, then repeat the same command"
                .to_string(),
        ),
        SquashPartAnswer::SourceNotInZone { squash_of } => refused(
            format!("zone {zone} holds neither commit {squash_of}, the squash's source, nor its replay"),
            "the zone branch",
            whole(),
        ),
        SquashPartAnswer::MergeInZone { commit } => refused(
            format!("zone {zone} holds merge commit {commit}, which cannot be moved as one change"),
            "the zone branch",
            whole(),
        ),
        SquashPartAnswer::ReorderMismatch { expected, found } => refused(
            format!("zone {zone}'s new order ends on tree {found}, not the old tip's tree {expected}"),
            "the zone branch",
            whole(),
        ),
        SquashPartAnswer::ReorderConflicted { commit, request, files } => {
            conflicted_report(zone, part, commit, request.as_deref(), files)
        }
    }
}

/// ReorderConflicted's report: exit 1 "conflict", owner the zone; the next line holds the conflicting commit's
/// request back too when --without held others and the commit carries one, else squashes the whole zone.
fn conflicted_report(zone: &str, part: &SquashPart, commit: &Oid, request: Option<&str>, files: &[PathBuf]) -> Report {
    let files: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
    let carries = request.map_or("which carries no request".to_string(), |request| format!("request {request}"));
    let mut lines = vec![format!("replaying commit {commit} ({carries}) in zone {zone}'s new order conflicts in:")];
    lines.extend(files.iter().cloned());
    lines.push("nothing was moved".to_string());
    let next = match (part, request) {
        (SquashPart::Without { requests }, Some(request)) => {
            let held: String = requests.iter().map(|held| format!(" --without {}", next_word(held))).collect();
            format!("ccwuji squash {}{held} --without {} --actor <name>", next_word(zone), next_word(request))
        }
        _ => format!("ccwuji squash {} --actor <name>", next_word(zone)),
    };
    let text = |name: &str, value: String| (name.to_string(), OutValue::Text(value));
    let fields = vec![
        text("zone", zone.to_string()),
        text("commit", commit.to_string()),
        ("request".to_string(), request.map_or(OutValue::Null, |request| OutValue::Text(request.to_string()))),
        ("files".to_string(), OutValue::Texts(files)),
        ("zone_move".to_string(), OutValue::Null),
    ];
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Conflict,
        outcome: "conflict".to_string(),
        lines,
        owner: Some(format!("zone {zone}")),
        next,
        fields,
    }
}
