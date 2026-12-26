use std::path::Path;

use wuji_types::{LandRefs, Oid, PublishAnswer};

use super::origin_moved_report;
use verbs::report::{next_word, partner_label, ExitCode, OutValue, Report};

const VERB: &str = "publish";

#[allow(clippy::too_many_arguments)]
pub fn publish_report(
    answer: &PublishAnswer,
    pushed: bool,
    push: bool,
    refs: &LandRefs,
    zones: &[String],
    requests: &[(String, String)],
    resolutions: &[(String, Oid)],
    folder: Option<&Path>,
) -> Report {
    let remote = &refs.remote;
    let origin_branch = &refs.origin_branch;
    let pushed_field = ("pushed".to_string(), OutValue::Bool(pushed));
    match answer {
        PublishAnswer::Published { origin } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "published".to_string(),
            lines: [
                if pushed {
                    format!("published {origin}: {remote}'s {origin_branch} and the local {origin_branch} are at it")
                } else {
                    format!(
                        "published {origin}: the local {origin_branch} is at it; this publish pushed nothing to \
                         {remote}"
                    )
                },
                removed_line(zones, requests),
            ]
            .into_iter()
            .chain(resolutions.iter().map(|(id, commit)| format!("{id} was landed on the resolution {commit}")))
            .collect(),
            owner: None,
            next: after_publish_next(zones, requests),
            fields: vec![
                ("origin".to_string(), OutValue::Text(origin.to_string())),
                ("resolutions".to_string(), resolutions_list(resolutions)),
                pushed_field,
            ],
        },
        PublishAnswer::OriginMoved { found } => {
            let mut report = origin_moved_report(found, push, refs, folder);
            report.fields.push(pushed_field);
            report
        }
        PublishAnswer::NothingToPublish => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "nothing-to-publish".to_string(),
            lines: vec!["no landing is waiting to be published".to_string()],
            owner: None,
            next: "nothing to do".to_string(),
            fields: vec![pushed_field],
        },
    }
}

fn removed_line(zones: &[String], requests: &[(String, String)]) -> String {
    if requests.is_empty() {
        return if zones.len() > 1 {
            format!("the landing state and the squash refs of zones {} are removed", zones.join(", "))
        } else {
            "the landing state and the zone's squash ref are removed".to_string()
        };
    }
    let members =
        requests.iter().map(|(zone, request)| partner_label(zone, Some(request.as_str()))).collect::<Vec<_>>().join(", ");
    if zones.is_empty() {
        format!("the landing state and the request squash refs of {members} are removed")
    } else {
        format!(
            "the landing state, the squash refs of zones {} and the request squash refs of {members} are removed",
            zones.join(", ")
        )
    }
}

fn after_publish_next(zones: &[String], requests: &[(String, String)]) -> String {
    let mut moved: Vec<&String> = Vec::new();
    for (zone, _) in requests {
        if !zones.contains(zone) && !moved.contains(&zone) {
            moved.push(zone);
        }
    }
    let moves: String = moved.iter().map(|zone| format!(" --move {}", next_word(zone))).collect();
    if zones.is_empty() && moves.is_empty() {
        return "ccwuji after-publish <zone> --actor <name> for each zone this landing published".to_string();
    }
    if zones.is_empty() {
        return format!("ccwuji after-publish{moves} --actor <name>");
    }
    zones
        .iter()
        .enumerate()
        .map(|(at, zone)| {
            let moves = if at == 0 { moves.as_str() } else { "" };
            format!("ccwuji after-publish {}{moves} --actor <name>", next_word(zone))
        })
        .collect::<Vec<_>>()
        .join(", then ")
}

fn resolutions_list(resolutions: &[(String, Oid)]) -> OutValue {
    OutValue::List(
        resolutions
            .iter()
            .map(|(change_id, commit)| {
                OutValue::Object(vec![
                    ("change_id".to_string(), OutValue::Text(change_id.clone())),
                    ("commit".to_string(), OutValue::Text(commit.to_string())),
                ])
            })
            .collect(),
    )
}
