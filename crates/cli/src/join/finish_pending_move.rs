//! Finishes the folder move of a request's last join rebase, of its joined partner request, of an undo of a join
//! rebase that is not a resolve step (the undo put the rebased branch back), or of a folder keep (the keep moved the
//! request branch to the kept attempt's tip), if one is pending: a kill or a refused move left it. A move whose
//! folder's index already holds the new tip's tree is finished (status's move_stalled rule) and is not repeated, since
//! git could refuse the repeat over a file that appeared since. An undo of a resolve step is no pending move: undo set
//! the index itself and kept the files. An
//! absorb's pending move, or an undo's of an absorb, is the folder's index only: the absorb touched no files, so the
//! index is set to the new tip's tree (follow_index) with no record rewrite, no snapshot and no move_folder.
//! Before the move it finishes the folder record's rewrite to the base the join op recorded (pending_base): for a
//! plain rebase (join's or resolve's) the zone tip replayed onto with no partners, for a partner rebase the new merge
//! and its partners, for a joined partner request the zone's tip before the join, with no partners; for an undo of a
//! join rebase, a partner one included, the base before that rebase. An op that recorded no base, and a folder keep,
//! leave the record as it is, except a joined partner request's, which joined_zone_base reads from its moves.
//! Shell API: run_absorb, run_join, run_resolve, run_save, run_undo, undo's folder_step and run_folder_release call it.
//! It passes the op's recorded folder_tree as move_folder's index_tree, None for a plain join's rebase, for a
//! joined partner request, for an undo's move and for a folder keep's. A refused move with a folder_tree goes through
//! index_back_to_old_tip; one with none leaves the index as git's refusal left it, the agent's staging kept.
//! No unit test: it reads the op log and the folder record, snapshots and moves the folder with git;
//! find_pending_move_tests and pending_base_tests cover the decisions and move_refusal_report_tests its refusal. The
//! integration tests crates/cli/tests/save_join_runs/{joins,recovery,processes,partner_join_tests,plain_base_tests,
//! absorb,join_dropped_receipt_tests}.rs, resolve_runs/{resolve_refusals,resolve_move_refusal_tests,resolve_catch_up,
//! resolve_base_tests}.rs and across_kits/undo_save_join_resolve/{rebases,killed,resolve_undo,base_undo,refusals}.rs
//! cover, with the ccwuji binary as a child process in a throwaway repository and a request folder: a kill after
//! join's rebase op and before the folder move (the branch ahead of the folder) is finished by the next join before
//! it saves, with the finished move in its report and the folder's work in the request's snapshot ref; a local edit
//! in the way of the pending move is exit 3 listing the paths, and once moved aside the next join finishes it; a
//! pending plain move refused with a staged edit keeps the staging (pending_plain_move_refusal_preserves_staged_edit);
//! with no move pending it moves nothing; after a join that dropped a receipt-only commit and the receipt written
//! again untracked, the finished move is not repeated by the next save or join; a resolve whose folder move is
//! refused (an edit on a path the zone changed), the files put back to the folder's version, then ccwuji join finishes
//! the move from the op's folder_tree; a kill
//! after resolve's final op, or after a partner request's join-zone-request op
//! (partner_join_killed_before_folder_move_finishes_on_repeat), and before the folder move is finished by the next
//! join; a kill after a partner request's join-zone-request op and before the record rewrite is finished by the next
//! join, the record naming the zone's tip before the join, with no partners
//! (partner_join_killed_before_record_rewrite_finishes_on_repeat); a kill after a plain join's rebase op and before
//! the folder move is finished by the next join, the record naming the zone tip
//! (plain_base_recovers_killed_rebase); a kill after a partner rebase's op and before the folder moves is finished
//! by the next save, the record naming the new merge (partner_base_recovers_killed_rebase); a kill after resolve's
//! final op and before the record rewrite is finished by the next save, the record naming the zone tip
//! (resolve_base_recovers_kill_before_record_rewrite); an undo of a plain join rebase puts the record's base back
//! (base_undo_plain_join_and_rejoin), and an undo of a partner rebase the cut merge and its partners
//! (partner_join_undo_restores_cut_boundary_and_rejoin); an undo whose folder move was refused is finished by the
//! next save, undo or join, the folder back at the tip before the rebase; an undo whose finish of a resolve's pending
//! move is refused again moves no ref, the index left at the old tip; after an undo of a resolve
//! step the next save, join or resolve moves no folder files; a kill after absorb's op and before the index move is
//! finished by the next absorb, the index set to the new tip and no file touched
//! (absorb_killed_before_the_index_move_is_finished_by_the_next_absorb), or by the next save, which names the finished
//! move (absorb_killed_before_the_index_move_is_finished_by_save); a killed absorb whose index is elsewhere is left
//! alone (absorb_killed_before_the_index_move_leaves_an_index_elsewhere_alone); an undo of an absorb puts the index
//! back with the files unchanged (absorb_folds_each_fix_into_its_commit_and_undo_puts_the_index_back).
//! crates/cli/tests/folder_runs/keep_pending_tests.rs covers a ccwuji folder keep killed before its request folder's
//! move, finished first by the next save, join, absorb, undo, resolve or folder release.

use folders::{move_folder, FolderError};
use gitio::{IndexTreeError, Oid};
use snapshot::{snapshot_folder, SnapshotError};

use super::{
    index_back_to_old_tip, move_refusal_report, moved_before, read_pending_move, rewrite_record_to, MoveCause,
    PendingMove, RequestRun,
};
use crate::report::{failure_report, Report};

/// Undo's verb: its reports name no ref the snapshot moved, so its refused move carries no moved line.
const UNDO: &str = "undo";

/// The pending move, finished: rewrite the folder record to the move's base; when the folder's index already holds
/// the new tip's tree (moved_already) give the move and false with no snapshot and no move; otherwise snapshot the
/// folder's work, then move the folder from the move's old tip to its new one, saved true from that snapshot, with the
/// op's folder_tree as the index tree (None for a plain join's rebase, a joined partner request, an undo's move and a
/// folder keep's). Gives the move and whether its snapshot moved the snapshot ref; (None, false) when no move is
/// pending. An absorb's move, or an undo's of one, is follow_index instead, giving the move and false.
/// The rewrite is rewrite_record_to with read_pending_move's base, none when the op recorded none or is a folder
/// keep; a recorded base that cannot be read, or a failed rewrite, is its failure_report for `verb` naming the
/// folder, with no moved line.
/// A failed read of the op log or the request ref is failure_report and a refused move move_refusal_report, each for
/// `verb`; a refused move whose snapshot wrote starts with moved_before's line for the snapshot ref, except under undo.
/// A MoveRefused with a folder_tree then goes through index_back_to_old_tip from the old tip; with none, it is as is.
/// A failed snapshot is what `on_snapshot_error` makes of it.
pub fn finish_pending_move(
    run: &RequestRun,
    verb: &str,
    on_snapshot_error: &dyn Fn(SnapshotError) -> Report,
) -> Result<(Option<PendingMove>, bool), Report> {
    let found =
        read_pending_move(&run.git, &run.folder.common, &run.request_ref).map_err(|why| failure_report(verb, &why))?;
    let Some((pending, base)) = found else {
        return Ok((None, false));
    };
    if matches!(pending.cause, MoveCause::Absorb | MoveCause::UndoAbsorb) {
        follow_index(run, verb, &pending)?;
        return Ok((Some(pending), false));
    }
    rewrite_record_to(run, verb, base, None, None)?;
    if moved_already(run, verb, &pending)? {
        return Ok((Some(pending), false));
    }
    let (excludes, cap) = (&run.settings.excludes, run.settings.cap_bytes);
    let taken = snapshot_folder(&run.folder.toplevel, &run.target, excludes, cap).map_err(on_snapshot_error)?;
    move_folder(
        &run.git,
        &run.folder.toplevel,
        &pending.old,
        &pending.new,
        true,
        &run.target.actor,
        pending.folder_tree.as_ref(),
    )
    .map_err(|error| {
        let moved = moved_before(false, taken.written && verb != UNDO, &run.request_ref);
        let report = Report { verb: verb.to_string(), ..move_refusal_report(&error, Vec::new(), moved.as_deref()) };
        match error {
            FolderError::MoveRefused { .. } => match &pending.folder_tree {
                Some(tree) => index_back_to_old_tip(&run.git, &run.folder.toplevel, &pending.old, tree, report),
                None => report,
            },
            _ => report,
        }
    })?;
    Ok((Some(pending), taken.written))
}

/// Whether the folder's index holds the tree of `pending`'s new tip: the move is finished. An unmerged index is not;
/// move_folder answers it. A git failure reading the index or the commit is failure_report for `verb`.
fn moved_already(run: &RequestRun, verb: &str, pending: &PendingMove) -> Result<bool, Report> {
    let fail = |error: &dyn std::fmt::Display| failure_report(verb, &error.to_string());
    match run.git.index_tree(&run.folder.toplevel) {
        Ok(index) => Ok(index == run.git.commit_info(&pending.new).map_err(|error| fail(&error))?.tree),
        Err(IndexTreeError::Unmerged { .. }) => Ok(false),
        Err(IndexTreeError::Git(error)) => Err(fail(&error)),
    }
}

/// The folder's index set to the tree of `pending`'s new tip, only while it holds the old tip's tree: an index
/// elsewhere (already moved, moved on by the agent, or unmerged) is left as it is, the rule status's move_stalled
/// reads. The folder's files are untouched. A git failure is failure_report for `verb`.
fn follow_index(run: &RequestRun, verb: &str, pending: &PendingMove) -> Result<(), Report> {
    let fail = |error: &dyn std::fmt::Display| failure_report(verb, &error.to_string());
    let tree = |tip: &Oid| run.git.commit_info(tip).map(|info| info.tree).map_err(|error| fail(&error));
    let at_old = match run.git.index_tree(&run.folder.toplevel) {
        Ok(index) => index == tree(&pending.old)?,
        Err(IndexTreeError::Unmerged { .. }) => false,
        Err(IndexTreeError::Git(error)) => return Err(fail(&error)),
    };
    if !at_old {
        return Ok(());
    }
    run.git.set_index(&run.folder.toplevel, &tree(&pending.new)?).map_err(|error| fail(&error))
}
