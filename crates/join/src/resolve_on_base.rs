//! resolve_on_base: continues a join that stopped on a conflict, answering with Rebased the base the request now
//! stands on, with no receipts. It takes no lock: the caller holds join-<zone> and has run recover. resolve is it
//! without the base.
//! No unit test: it is resolve_on_base_settling with a matcher that matches nothing, which runs git, applies ops and
//! reads, writes and removes real files; decide_resolve_tests covers its decisions, rebase_op_tests and
//! op_applied_tests the op; continue_replay's header lists the continued replay's integration cases.
//! Integration tests are to cover, in a throwaway repository:
//! - with no state, resolve refuses, saying there is nothing to resolve;
//! - a first run writes the conflicted tree's versions of the conflicted paths into the folder, markers included,
//!   and answers the files; a first run repeated rewrites the same files;
//! - a conflicted path the conflicted tree lacks (rename/rename) is skipped by the first run and listed in the answer;
//! - a first run lists a conflicted gitlink (submodule) apart, with its next step, and writes no file for it;
//! - a next run takes a conflicted gitlink from the caller's tree through tree_with_paths_answered, with no marker check
//!   on it;
//! - a next run refuses while a marker remains, naming each file and line;
//! - a next run with the markers gone commits the conflicted tree with the conflicted paths taken from the caller's
//!   tree as the resolved commit, edits outside them left out and, clean, moves the request branch by one op,
//!   removes wuji-join.json and answers Rebased: a conflict lists files, writes markers, resolves and joins;
//! - conflicted again, it writes a new state for the new commit, moves no ref and lists the files;
//! - a next run repeated after a clean finish finds no state; a kill mid-join recovers and a repeat finishes once:
//!   a kill after the op, then a repeat, removes the state and moves nothing more;
//! - a kill after rebased_to is saved and before the op, then a repeat, applies the op and answers Rebased;
//! - a request branch moved since the pause is refused as StateStale, wuji-join.json kept;
//! - a conflicted path that became a folder in the caller's tree is refused as ConflictedPathIsFolder naming it, and
//!   join moves no ref;
//! - a resolve over two rounds answers Rebased with folder_tree = the old request tip's tree with every round's
//!   paths taken from the caller's tree;
//! - a kill after the final op and before the state's removal, then a repeat, answers the same Rebased with the same
//!   folder_tree, read from the state;
//! - an earlier round's path that became a folder is refused as ConflictedPathIsFolder naming it, the state kept.
//!
//! tests/partner_base moved_partner_replay_conflict_resolves_with_new_base covers the base: a join paused on a new
//! partner merge answers no base with FilesWritten, and that merge and its partners with Rebased.
//! tests/partner_base/recorded_base.rs partner_resolve_records_bases_and_survives_undo and
//! plain_resolve_records_bases_and_survives_undo cover the answered base after a remerge and after a plain replay
//! (the zone tip replayed onto), and the base before and after the final op records.
//!
//! The final op records folder_tree in its values under "folder_tree" and the state wuji-join.json held before
//! the final run under "join_state", which restore_join_state reads back, then, for a state join_on_base_with_settling paused,
//! the base before and after under "base_before" and "base_after", which recorded_base reads back, then one
//! `resolution <key>` value per store key its rounds wrote, which put_back_resolutions reads back
//! (tests/resolution/put_back.rs); while the state
//! exists a repeat answers from it; once it is removed resolve answers NothingToResolve and the cli's pending-move
//! detector reads folder_tree from the op. real_join.rs a_completed_resolve_records_folder_tree_on_its_final_op
//! covers the op's values, a resolution value among them.

use crate::receipts::Receipts;
use crate::resolve_on_base_settling::resolve_on_base_settling;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// resolve_on_base_settling with no receipts: nothing settles, so the answer is the resolve alone.
pub(crate) fn resolve_on_base(
    git: &Git,
    folder: &Path,
    tree: &Oid,
    actor: &str,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    resolve_on_base_settling(git, folder, tree, actor, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
