use std::path::Path;

use wuji_types::{HotfixJudged, LandRefs, Oid};

use super::hotfix_remote_stand_report;
use crate::integration_folder::integration_folder_line;
use crate::landing::{hotfix_refusal_words, landing_refusal};
use verbs::report::{next_word, ExitCode, OutValue, Report};

const VERB: &str = "publish-hotfix";
const IN_FLIGHT: &str = "the landing in flight stays; its publish will land it again on the new origin";

pub fn publish_hotfix_report(
    outcome: &HotfixJudged,
    hotfix: &Oid,
    push: bool,
    refs: &LandRefs,
    in_flight: bool,
    zones: &[String],
    folder: Option<&Path>,
) -> Result<Report, Report> {
    let (remote, origin_branch) = (&refs.remote, &refs.origin_branch);
    let repeat = if push {
        "ccwuji publish-hotfix <commit> --actor <name>"
    } else {
        "ccwuji publish-hotfix <commit> --no-push --actor <name>"
    };
    let text = |name: &str, value: &Oid| (name.to_string(), OutValue::Text(value.to_string()));
    let flag = |name: &str, value: bool| (name.to_string(), OutValue::Bool(value));
    Ok(match outcome {
        HotfixJudged::RemoteBehind { found, expected } => {
            return Err(hotfix_remote_stand_report(refs, hotfix, found.as_ref(), expected, false));
        }
        HotfixJudged::RemoteDiverged { found, expected } => {
            return Err(hotfix_remote_stand_report(refs, hotfix, Some(found), expected, true));
        }
        HotfixJudged::PushRefused { refname, refusal } => {
            let refusal = hotfix_refusal_words(refusal);
            let mut report = landing_refusal(
                VERB,
                vec![format!("{remote} refused {refname}: {refusal}")],
                &format!("the remote {remote}"),
                format!("clear what the remote refused, then ccwuji publish-hotfix {hotfix} --actor <name>"),
            );
            report.outcome = "push-refused".to_string();
            report.fields = vec![
                ("refname".to_string(), OutValue::Text(refname.clone())),
                ("refusal".to_string(), OutValue::Text(refusal)),
                flag("pushed", false),
            ];
            return Err(report);
        }
        HotfixJudged::Published { origin, integration_followed, pushed } => Report {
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
        HotfixJudged::OriginMoved { found } => Report {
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
        HotfixJudged::NotOnOrigin { parents, origin } => Report {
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
    })
}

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
