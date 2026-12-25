use wuji_types::{GuardFile, OplogError, PromoteError};

use super::VERB;
use crate::landing::{checked_out_report, landing_refusal, oplog_failure_report, push_refusal_words};
use verbs::lock::busy_lock_report;
use verbs::report::{failure_report, next_word, ExitCode, OutValue, Report};

const PUBLISHER: &str = "whoever publishes this repository";

pub(super) fn promote_error_report(
    error: &PromoteError,
    file: &GuardFile,
    remote: &str,
    branch: &str,
    commit: &str,
) -> Report {
    let repeat = || format!("ccwuji promote {} {}", next_word(branch), next_word(commit));
    match error {
        PromoteError::NotProtected { branch } => {
            let next = if branch == &file.refs.origin_branch {
                format!("nothing to do: {branch} is the origin branch, which ccwuji land publishes to; promote moves only protected branches")
            } else if branch == &file.refs.integration_branch {
                format!("nothing to do: {branch} is the integration branch, which ccwuji land moves; promote moves only protected branches")
            } else {
                install(file, branch)
            };
            landing_refusal(
                VERB,
                vec![format!("{branch} is not a protected branch of this repository"), "nothing moved".into()],
                "whoever sets up Wuji in this repository",
                next,
            )
        },
        PromoteError::CheckedOut { branch, paths } => checked_out_report(VERB, branch, paths),
        PromoteError::NoCommit { commit } => Report {
            verb: VERB.into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines: vec![format!("{commit:?} names no commit in this repository; nothing moved")],
            owner: None,
            next: "name a commit git can resolve (its object ID, or a branch), then repeat".into(),
            fields: vec![],
        },
        PromoteError::NotForward { found, to } => Report {
            outcome: "not-forward".into(),
            fields: vec![
                ("found".into(), OutValue::Text(found.to_string())),
                ("to".into(), OutValue::Text(to.to_string())),
            ],
            ..landing_refusal(
                VERB,
                vec![
                    format!("{branch} is at {found}, which {to} does not hold: a protected branch moves only forward"),
                    "nothing moved or pushed".into(),
                ],
                PUBLISHER,
                format!("promote a commit that holds {found}"),
            )
        },
        PromoteError::RemoteDiverged { found, to } => Report {
            outcome: "remote-diverged".into(),
            fields: vec![
                ("found".into(), OutValue::Text(found.to_string())),
                ("to".into(), OutValue::Text(to.to_string())),
                ("pushed".into(), OutValue::Bool(false)),
            ],
            ..landing_refusal(
                VERB,
                vec![
                    format!("{remote}'s {branch} is at {found}, which neither holds {to} nor is held by it"),
                    "nothing pushed or moved".into(),
                ],
                PUBLISHER,
                format!("decide which line stands (Wuji moves a protected branch only forward), then {}", repeat()),
            )
        },
        PromoteError::PushRefused { refname, refusal } => landing_refusal(
            VERB,
            vec![
                format!("the remote {remote} refused the push of {refname}: {}", push_refusal_words(refusal)),
                format!("{branch} was not moved here"),
            ],
            &format!("the remote {remote}"),
            format!("clear what the remote refused, then {}", repeat()),
        ),
        PromoteError::PushNotRecorded { pushed, .. } => Report {
            next: repeat(),
            ..failure_report(
                VERB,
                &format!(
                    "the push ran ({}) but the op log did not record it",
                    if *pushed { "pushed" } else { "refused" }
                ),
            )
        },
        PromoteError::OpFailed(record) => Report {
            next: repeat(),
            ..failure_report(VERB, &format!("op {} failed to move refs/heads/{branch}", record.op_id))
        },
        PromoteError::Oplog(error) => log_error(error),
        PromoteError::Git(_) => failure_report(VERB, "git failed while reading refs or talking to the remote"),
    }
}

fn log_error(error: &OplogError) -> Report {
    match error {
        OplogError::Lock(lock) => busy_lock_report(VERB, lock, "an earlier step of this promote may already have run"),
        OplogError::Git(_) => oplog_failure_report(VERB, error),
        _ => failure_report(VERB, "the op log could not be read or written"),
    }
}

fn install(file: &GuardFile, branch: &str) -> String {
    let mut next = String::from("ccwuji guard install");
    if let Some(chain) = &file.chain {
        next.push_str(" --chain ");
        next.push_str(&next_word(chain));
    }
    for name in file.protected.iter().map(String::as_str).chain([branch]) {
        next.push_str(" --protect ");
        next.push_str(&next_word(name));
    }
    next.push_str(" --actor <name>");
    next
}
