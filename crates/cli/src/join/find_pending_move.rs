//! The detector of the folder move of a request's last mover, which a kill or a refused move may have left undone:
//! a join rebase's, a joined partner request's (a "join-zone-request" op), an undo's that put a plain join rebase
//! back, an absorb's, an undo's that put an absorb back (for these two only the folder's index moves), or a folder
//! keep's (a "folder-keep" op). An undo of a resolve's final join step is none: undo puts the paused join back and
//! sets the index itself, keeping the folder's files.
//! absorb, join, resolve, save, undo and folder release finish the move; status only reports it, and only while the
//! folder's index is not at the new tip (read_stalled_move).
//! Tested by find_pending_move_tests.rs, including an undo whose reversed op's Done record decides (a resolve step,
//! one missing from the log or one that only failed) and a join-zone-request whose request move decides, and by
//! find_pending_move_keep_tests.rs for the folder-keep op.

use ::join::FOLDER_TREE;
use gitio::Oid;
use oplog::{OpPhase, OpRecord, ValuedRecord};

use super::{MoveCause, PendingMove};
use crate::report::is_zero_oid;
use crate::undo_reason::{done_record, is_resolve_step, reversed_op};

/// The last Done record in `records` (log order) holding a move of `request_ref` that changes it, or any move of it
/// in a "folder-keep" record, decides. Intent and Failed records moved nothing and are skipped; recover has settled
/// open intents before this is read, and status, which runs no recover, gives it the log settled in memory by
/// recovered_records, writing nothing. A folder-keep whose request move leaves the ref where it was (the kept
/// attempt's tip was the request's tip) ends the search with None: no older op is read past it.
/// Some only when that move has an old tip and its new tip is `branch_at`, where the request branch stands, and the
/// record is one of these kinds:
/// - a "join-rebase" (the op kind join's rebase and resolve's final join step write): the move from that old tip to
///   that new tip, cause Rebase, with folder_tree the tree in that record's first value pair named FOLDER_TREE. No
///   such pair, or a value that is not an Oid, is folder_tree None: then move_folder_with_receipts makes the plain
///   move, which git refuses rather than overwrite anything but an untracked receipt, so only a receipt is lost;
/// - a "join-zone-request" (the op join_on_base_with_settling writes (zone_joined) for a joined partner request,
///   which moves the zone ref and the request ref to one commit): the move of `request_ref` from that old tip to that
///   new tip, cause Rebase, folder_tree None, a plain two-tree move; its move of the zone ref is not read;
/// - an "undo" whose reason reversed_op reads as an undo of a "join-rebase" op that was not a resolve step: the move
///   from the rebased tip back to the tip before the rebase, cause Undo, folder_tree None. The reversed op is a
///   resolve step when its done_record is_resolve_step; then the undo is None, since undo itself put the paused join
///   back and set the index to the branch's tree, keeping the folder's files. A reversed op with no Done record in
///   `records` counts as a plain rebase;
/// - an "absorb" (the op absorb writes, which moves the request ref and no files): the move from that old tip to that
///   new tip, cause Absorb, folder_tree None;
/// - an "undo" whose reason reversed_op reads as an undo of an "absorb" op: the move from the absorb's tip back to the
///   tip before it, cause UndoAbsorb, folder_tree None;
/// - a "folder-keep" (the op `ccwuji folder keep` writes, folders' keep_op): the move from the request's tip to the
///   kept attempt's tip, cause Keep with attempt k from kept_attempt, folder_tree None. A folder-keep that deletes no
///   attempt branch from the kept tip is None.
///
/// The values of an undo, of a join-zone-request, of an absorb, of a folder-keep, and of any record other than these
/// kinds and the reversed op, are never read. Any other last mover (a save, a folder move, an undo of another kind or
/// with a reason it cannot read) or a branch elsewhere or absent is None.
///
/// After the folder move has finished this still answers Some, because move_folder_with_receipts logs no op when the
/// branch already stands at the new tip; finishing it again moves nothing (finish_pending_move sees the folder's index
/// already at the new tip's tree). The next save that moves the branch writes a later op, which ends it.
pub fn find_pending_move(records: &[ValuedRecord], request_ref: &str, branch_at: Option<&Oid>) -> Option<PendingMove> {
    let (valued, last) = records.iter().rev().filter(|valued| valued.record.phase == OpPhase::Done).find_map(|valued| {
        let keep = valued.record.kind == "folder-keep";
        valued
            .record
            .moves
            .iter()
            .find(|one| one.refname == request_ref && (keep || one.old.as_ref() != Some(&one.new)))
            .map(|one| (valued, one))
    })?;
    let record = &valued.record;
    if branch_at != Some(&last.new) || last.old.as_ref() == Some(&last.new) {
        return None;
    }
    let (cause, folder_tree) = match record.kind.as_str() {
        "join-rebase" => (
            MoveCause::Rebase,
            valued
                .values
                .iter()
                .find(|(name, _)| name == FOLDER_TREE)
                .and_then(|(_, hex)| Oid::parse(hex).ok()),
        ),
        "join-zone-request" => (MoveCause::Rebase, None),
        "absorb" => (MoveCause::Absorb, None),
        "undo" if reversed_op(&record.reason).is_some_and(|(kind, _)| kind == "absorb") => {
            (MoveCause::UndoAbsorb, None)
        }
        "undo" if undoes_plain_rebase(records, &record.reason) => (MoveCause::Undo, None),
        "folder-keep" => (MoveCause::Keep { attempt: kept_attempt(record, request_ref, &last.new)? }, None),
        _ => return None,
    };
    Some(PendingMove {
        request_ref: request_ref.to_string(),
        old: last.old.clone()?,
        new: last.new.clone(),
        op_id: record.op_id.clone(),
        folder_tree,
        cause,
    })
}

/// Whether `reason` reads as an undo of a "join-rebase" op whose Done record in `records`, if any, is no resolve step.
fn undoes_plain_rebase(records: &[ValuedRecord], reason: &str) -> bool {
    reversed_op(reason).is_some_and(|(kind, op_id)| {
        kind == "join-rebase" && !done_record(records, &op_id).is_some_and(is_resolve_step)
    })
}

/// The k of the first move in `record` (record order) that deletes an attempt branch
/// `refs/heads/try/<zone>/<request>/<k>` of `request_ref` (`refs/heads/req/<zone>/<request>`) from `kept_tip` (its
/// old is `kept_tip`, its new all zeros), parsed as u32. None when `request_ref` has no req prefix, no move has that
/// shape, or the first one's k is not a u32.
fn kept_attempt(record: &OpRecord, request_ref: &str, kept_tip: &Oid) -> Option<u32> {
    let prefix = format!("refs/heads/try/{}/", request_ref.strip_prefix("refs/heads/req/")?);
    record
        .moves
        .iter()
        .filter(|one| one.old.as_ref() == Some(kept_tip) && is_zero_oid(&one.new))
        .find_map(|one| one.refname.strip_prefix(&prefix))?
        .parse()
        .ok()
}
