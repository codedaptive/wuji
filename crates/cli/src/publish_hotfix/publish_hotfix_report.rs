//! The report of a `ccwuji publish-hotfix` that land's publish_hotfix_recorded answered with a HotfixOutcome
//! (SPEC-cli 06's publish-hotfix row; SPEC-land 11).

use std::path::Path;

use land::{HotfixOutcome, LandRefs};
use wuji_types::Oid;

use crate::integration_folder::integration_folder_line;
use crate::report::{next_word, ExitCode, OutValue, Report};

const VERB: &str = "publish-hotfix";
/// The line of a Published hotfix that left a landing in flight as it was (SPEC-cli 06).
const IN_FLIGHT: &str = "the landing in flight stays; its publish will land it again on the new origin";

/// `push` is false under --no-push; `in_flight` whether a landing state stood before the call; `zones` are the
/// config's zones in name order; `folder` the integration folder moved with integration, if any.
/// - Published: exit 0 "published". Its line names the remote's and the local origin branch when pushed, else the
///   local one only and that nothing was pushed. Integration followed: a line saying so and integration_folder_line;
///   else IN_FLIGHT with a landing in flight, or that integration was not at the old origin and stays. Next: one
///   `ccwuji after-publish --move <zone>...` naming every zone, each through report::next_word (one shell word in
///   plain, raw in --json), or nothing to do with none. Fields origin, pushed, integration_followed.
/// - OriginMoved: exit 3 "origin-moved": someone else moved the remote's origin branch to `found`, the hotfix not
///   published; the local origin branch caught up to it and nothing backed out; the folder's line when one moved.
///   Owned by whoever pushed `found`; next puts the fix on `found`, then publishes it. Fields found, folder, pushed.
/// - NotOnOrigin: exit 3 "not-on-origin", naming the hotfix's parents and the local origin's tip, nothing moved.
///   Owned by whoever made the hotfix; next puts the fix on that tip, then publishes it. Fields parents, origin,
///   pushed.
pub fn publish_hotfix_report(
    outcome: &HotfixOutcome,
    push: bool,
    refs: &LandRefs,
    in_flight: bool,
    zones: &[String],
    folder: Option<&Path>,
) -> Report {
    let (remote, origin_branch) = (&refs.remote, &refs.origin_branch);
    let repeat = if push {
        "ccwuji publish-hotfix <commit> --actor <name>"
    } else {
        "ccwuji publish-hotfix <commit> --no-push --actor <name>"
    };
    let text = |name: &str, value: &Oid| (name.to_string(), OutValue::Text(value.to_string()));
    let flag = |name: &str, value: bool| (name.to_string(), OutValue::Bool(value));
    match outcome {
        HotfixOutcome::Published { origin, integration_followed, pushed } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "published".to_string(),
            lines: std::iter::once(if *pushed {
                format!("published the hotfix {origin}: {remote}'s {origin_branch} and the local {origin_branch} are at it")
            } else {
                format!("published the hotfix {origin}: the local {origin_branch} is at it; nothing was pushed to {remote}")
            })
            .chain(integration_lines(*integration_followed, in_flight, origin, origin_branch, folder))
            .collect(),
            owner: None,
            next: after_hotfix_next(zones),
            fields: vec![text("origin", origin), flag("pushed", *pushed), flag("integration_followed", *integration_followed)],
        },
        HotfixOutcome::OriginMoved { found } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Refused,
            outcome: "origin-moved".to_string(),
            lines: [
                format!("someone else moved {remote}'s {origin_branch} to {found}; the hotfix was not published"),
                format!("the local {origin_branch} caught up to {found} and nothing was backed out"),
            ]
            .into_iter()
            .chain(folder.map(|_| integration_folder_line(folder, found)))
            .collect(),
            owner: Some(format!("whoever pushed {found} to {remote}")),
            next: format!("put the fix on {found}, then {repeat}"),
            fields: vec![
                text("found", found),
                ("folder".to_string(), folder.map_or(OutValue::Null, |path| OutValue::Text(path.display().to_string()))),
                flag("pushed", false),
            ],
        },
        HotfixOutcome::NotOnOrigin { parents, origin } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Refused,
            outcome: "not-on-origin".to_string(),
            lines: vec![
                format!(
                    "the hotfix's parents are {}, not the local {origin_branch}'s tip {origin} alone",
                    if parents.is_empty() { "none".to_string() } else { join(parents) }
                ),
                "nothing was moved".to_string(),
            ],
            owner: Some("whoever made the hotfix".to_string()),
            next: format!("put the fix on {origin}, one commit whose only parent is {origin}, then {repeat}"),
            fields: vec![
                ("parents".to_string(), OutValue::Texts(parents.iter().map(Oid::to_string).collect())),
                text("origin", origin),
                flag("pushed", false),
            ],
        },
    }
}

/// Published's lines on integration: followed (with the folder's line), left for a landing in flight, or left where
/// it stood off the old origin.
fn integration_lines(
    followed: bool,
    in_flight: bool,
    origin: &Oid,
    origin_branch: &str,
    folder: Option<&Path>,
) -> Vec<String> {
    match (followed, in_flight) {
        (true, _) => vec![format!("integration followed it to {origin}"), integration_folder_line(folder, origin)],
        (false, true) => vec![IN_FLIGHT.to_string()],
        (false, false) => vec![format!("integration was not at the old {origin_branch}, so it stays where it is")],
    }
}

/// `ccwuji after-publish --move <zone>...` naming every zone, each a fill-in word; with none, nothing to do.
fn after_hotfix_next(zones: &[String]) -> String {
    if zones.is_empty() {
        return "nothing to do".to_string();
    }
    let moves: String = zones.iter().map(|zone| format!(" --move {}", next_word(zone))).collect();
    format!("ccwuji after-publish{moves} --actor <name>")
}

fn join(oids: &[Oid]) -> String {
    oids.iter().map(Oid::to_string).collect::<Vec<_>>().join(", ")
}
