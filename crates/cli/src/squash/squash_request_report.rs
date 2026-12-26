use std::path::PathBuf;

use wuji_types::{landing_name, Oid, SquashAnswer, SquashRequestAnswer};

use super::squash_report;
use crate::landing::landing_refusal;
use verbs::report::{next_word, ExitCode, OutValue, Report};

const VERB: &str = "squash";

pub(crate) fn squash_request_report(zone: &str, request: &str, answer: &SquashRequestAnswer) -> Report {
    let label = landing_name(zone, Some(request));
    let whole = || format!("ccwuji squash {} --actor <name>", next_word(zone));
    match answer {
        SquashRequestAnswer::Squashed(squashed) => squashed_report(zone, request, squashed),
        SquashRequestAnswer::ReplayConflicted { commit, files } => conflicted_report(zone, request, commit, files),
        SquashRequestAnswer::MergeInRequest { commit } => landing_refusal(
            VERB,
            vec![
                format!("commit {commit} of {label} is a merge, so it cannot be squashed alone"),
                "nothing moved".to_string(),
            ],
            "the request's history",
            whole(),
        ),
        SquashRequestAnswer::Landing { commit, change_id } => landing_refusal(
            VERB,
            vec![
                format!(
                    "squash {commit} of {label} is the landing in flight (change {change_id}), so it cannot \
                     be squashed again"
                ),
                "nothing was moved".to_string(),
            ],
            "the landing in flight",
            "ccwuji publish --actor <name> or ccwuji back-out --actor <name>, then repeat the same command"
                .to_string(),
        ),
    }
}

fn squashed_report(zone: &str, request: &str, answer: &SquashAnswer) -> Report {
    let label = landing_name(zone, Some(request));
    let mut report = squash_report(zone, answer);
    match answer {
        SquashAnswer::Made(squash) => {
            if let Some(line) =
                report.lines.iter_mut().find(|line| **line == format!("it squashes zone tip {}", squash.source))
            {
                *line = format!("it squashes {label} at commit {}", squash.source);
            }
        }
        SquashAnswer::Same(_) => {}
        _ => return report,
    }
    let refname = format!("refs/wuji/request-squash/{zone}/{request}");
    report.lines.insert(0, format!("squashed {label} alone at {refname}"));
    report.fields.push(("request".to_string(), OutValue::Text(request.to_string())));
    report.fields.push(("ref".to_string(), OutValue::Text(refname)));
    report
}

fn conflicted_report(zone: &str, request: &str, commit: &Oid, files: &[PathBuf]) -> Report {
    let label = landing_name(zone, Some(request));
    let files: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
    let mut lines = vec![format!("commit {commit} of {label} does not apply to origin without the zone's other work")];
    lines.extend(files.iter().cloned());
    lines.push("nothing was written and no ref moved".to_string());
    let text = |name: &str, value: &str| (name.to_string(), OutValue::Text(value.to_string()));
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Conflict,
        outcome: "conflict".to_string(),
        lines,
        owner: Some(format!("zone {zone}")),
        next: format!("ccwuji squash {} --actor <name>", next_word(zone)),
        fields: vec![
            text("zone", zone),
            text("request", request),
            text("commit", &commit.to_string()),
            ("files".to_string(), OutValue::Texts(files)),
        ],
    }
}
