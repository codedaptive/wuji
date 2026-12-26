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
use wuji_types::{GitError, IndexTreeError, Oid};

use super::{PendingMove, RequestRun};
use verbs::report::{failure_report, git_folder_gone, Report};

pub(crate) fn follow_index(
    run: &RequestRun,
    verb: &str,
    earlier: &[String],
    pending: &PendingMove,
) -> Result<(), Report> {
    let folder = run.folder.toplevel.as_path();
    let fail = |error: &GitError| {
        git_folder_gone(verb, error, folder, earlier.to_vec())
            .unwrap_or_else(|| failure_report(verb, &error.to_string()))
    };
    let tree = |tip: &Oid| run.git.commit_info(tip).map(|info| info.tree).map_err(|error| fail(&error));
    let at_old = match run.git.index_tree(folder) {
        Ok(index) => index == tree(&pending.old)?,
        Err(IndexTreeError::Unmerged { .. }) => false,
        Err(IndexTreeError::Git(error)) => return Err(fail(&error)),
    };
    if !at_old {
        return Ok(());
    }
    run.git.set_index(folder, &tree(&pending.new)?).map_err(|error| fail(&error))
}
