//! follow_index: an absorb's pending move, or an undo's of an absorb, finished: the folder's index set to the new tip's
//! tree while it holds the old tip's, the files untouched (the absorb touched none). Caller: finish_pending_move.
//! No sibling test: its reads and its set are git's on a real folder's index, so a test of it runs real git, which
//! makes it an integration test. The integration tests in
//! crates/cli/tests/save_join_runs/absorb.rs cover it through the binary: a kill after absorb's op and before the index
//! move is finished by the next absorb, the index set to the new tip and no file touched
//! (absorb_killed_before_the_index_move_is_finished_by_the_next_absorb), or by the next save, which names the finished
//! move (absorb_killed_before_the_index_move_is_finished_by_save); a killed absorb whose index is elsewhere is left
//! alone (absorb_killed_before_the_index_move_leaves_an_index_elsewhere_alone); an undo of an absorb puts the index
//! back with the files unchanged (absorb_folds_each_fix_into_its_commit_and_undo_puts_the_index_back).

use wuji_api::{GitFolder, GitObjects};
use wuji_types::{IndexTreeError, Oid};

use super::{PendingMove, RequestRun};
use verbs::report::{failure_report, Report};

/// The folder's index set to the tree of `pending`'s new tip, only while it holds the old tip's tree: an index
/// elsewhere (already moved, moved on by the agent, or unmerged) is left as it is, the rule status's move_stalled
/// reads. The folder's files are untouched. A git failure is failure_report for `verb`.
pub(crate) fn follow_index(run: &RequestRun, verb: &str, pending: &PendingMove) -> Result<(), Report> {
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
