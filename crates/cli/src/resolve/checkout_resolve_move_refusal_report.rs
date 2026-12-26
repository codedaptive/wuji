use verbs::report::{Holder, Report};
use wuji_types::{FolderError, Oid};

use super::resolve_move_refusal_report;
use crate::join::checkout_move_refusal_report;

pub(crate) fn checkout_resolve_move_refusal_report(
    error: &FolderError,
    parent: &str,
    (snapshot_ref, snapshot_commit): (&str, &Oid),
    before: Vec<String>,
    moved: Option<&str>,
) -> Report {
    if !matches!(error, FolderError::MoveRefused { .. }) {
        return checkout_move_refusal_report("resolve", error, before, moved);
    }
    resolve_move_refusal_report(error, snapshot_ref, snapshot_commit, before, moved, Holder::Checkout, parent)
}
