use wuji_types::{ChangeId, Oid, SquashError, WithdrawError};

use super::{landing_refusal, landing_state_error_report, oplog_failure_report, squash_error_report};
use verbs::report::{failure_report, next_word, partner_label, Report};

pub fn withdraw_error_report(verb: &str, request: Option<&str>, error: &WithdrawError) -> Report {
    match error {
        WithdrawError::Squash(error) => squash_error_report(verb, error),
        WithdrawError::Git(_) => failure_report(
            verb,
            "git failed while reading the repository's common dir or building the op that deletes the squash ref",
        ),
        WithdrawError::Oplog(error) => oplog_failure_report(verb, error),
        WithdrawError::State(error) => landing_state_error_report(verb, error),
        WithdrawError::Published { zone, commit, origin } => published_refusal(verb, zone, request, commit, origin),
        WithdrawError::Landing { zone, commit, change_id } => {
            landing_refusal_of(verb, zone, request, commit, change_id)
        }
        WithdrawError::OpFailed(record) => squash_error_report(verb, &SquashError::OpFailed(record.clone())),
        WithdrawError::OpRepeated(record) => squash_error_report(verb, &SquashError::OpRepeated(record.clone())),
    }
}

fn nothing_moved(line: String) -> Vec<String> {
    vec![line, "nothing was moved".to_string()]
}

fn published_refusal(verb: &str, zone: &str, request: Option<&str>, commit: &Oid, origin: &Oid) -> Report {
    let (whose, owner, next) = match request {
        None => (
            format!("zone {zone}"),
            "the squash ref",
            format!(
                "commit new work on zone {zone}, then ccwuji squash {} --actor <name> starts a new change",
                next_word(zone)
            ),
        ),
        Some(request) => (
            partner_label(zone, Some(request)),
            "the request squash ref",
            format!(
                "commit new work in request {request}, then ccwuji squash {} --only {} --actor <name> starts a new \
                 change",
                next_word(zone),
                next_word(request)
            ),
        ),
    };
    landing_refusal(
        verb,
        nothing_moved(format!(
            "squash {commit} of {whose} is already in origin (at {origin}): it was published and cannot be withdrawn"
        )),
        owner,
        next,
    )
}

fn landing_refusal_of(
    verb: &str,
    zone: &str,
    request: Option<&str>,
    commit: &Oid,
    change_id: &ChangeId,
) -> Report {
    let (whose, only) = match request {
        None => (format!("zone {zone}"), String::new()),
        Some(request) => (partner_label(zone, Some(request)), format!(" --only {}", next_word(request))),
    };
    landing_refusal(
        verb,
        nothing_moved(format!(
            "squash {commit} of {whose} is the landing in flight (change {change_id}), so it cannot be withdrawn"
        )),
        "the landing in flight",
        format!("ccwuji back-out --actor <name>, then ccwuji withdraw {}{only} --actor <name>", next_word(zone)),
    )
}
