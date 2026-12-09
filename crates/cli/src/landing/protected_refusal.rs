//! A protected ref's refusal (OplogError::Protected): exit 3, naming the ref, its protector and the move refused,
//! never oplog's Display text. oplog_failure_report calls it for its Protected arm, and commit-files in a zone folder
//! for the op that moves zone/<zone>.

use gitio::Oid;

use super::landing_refusal;
use crate::report::{is_zero_oid, Report};

/// A protected ref's move that is neither a fast-forward nor a creation: an all-zero `new` is a delete, a None
/// `current` an absent ref. Refused (exit 3), owner "whoever publishes this repository", the line naming the ref, its
/// protector and the move (a delete, or a move from `current`, "nothing" when absent, to `new`); next finds what
/// moved the ref in the log, then repeats.
pub(crate) fn protected_refusal(verb: &str, refname: &str, current: Option<&Oid>, new: &Oid, by: &str) -> Report {
    let line = if is_zero_oid(new) {
        format!("{refname} is protected by {by}: deleting it is refused")
    } else {
        let current = current.map_or_else(|| "nothing".to_string(), Oid::to_string);
        format!(
            "{refname} is protected by {by}: moving it from {current} to {new} is not a fast-forward, so nothing \
             moved"
        )
    };
    let next = format!("find what moved {refname} with ccwuji log --ref {refname}, then repeat");
    landing_refusal(verb, vec![line], "whoever publishes this repository", next)
}
