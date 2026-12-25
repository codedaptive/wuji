//! index_back_to_old_tip: after a folder move with a folder_tree refused for edits in the way, the folder's index set
//! back to the request's old tip, the files untouched. Callers: resolve's run_resolve (the move after its rebase) and
//! finish_pending_move (a pending move retried by join, save, undo, resolve, absorb or folder release, refused again),
//! each only for a move with a folder_tree.
//! No sibling test: it runs git on a real folder. The integration tests cover it through the binary:
//! crates/cli/tests/resolve_runs/resolve_move_refusal_tests.rs, after resolve's refused move the folder's index is the
//! old tip's tree and the local edits stand; crates/cli/tests/across_kits/undo_save_join_resolve/refusals.rs, an undo
//! whose finish of the pending resolve move is refused leaves the index at the old tip and moves no ref.

use std::path::Path;

use gitio::Git;
use wuji_api::GitFolder;
use wuji_types::Oid;

use verbs::report::Report;

/// A folder move with a `folder_tree` refused for edits in the way (MoveRefused) leaves the folder's index at the old
/// tip, whichever verb ran it, since move_folder_with_receipts' second try may have set it to `folder_tree`, a tree the
/// branch never held. Sets the index of `folder` to `from`'s tree (set_index keeps the files), and gives `report` as it
/// is.
/// A move with no folder_tree is not passed here: git's two-tree move refuses with the index as it was, the agent's
/// staging kept. Every caller's op moved the branch before the folder move, so HEAD stands at the new tip, status
/// reads the index as the stalled move and the next verb's finish_pending_move finishes it. When set_index fails,
/// `report` gains one last line naming why and that the index stands at `folder_tree`.
pub fn index_back_to_old_tip(git: &Git, folder: &Path, from: &Oid, folder_tree: &Oid, report: Report) -> Report {
    let Err(why) = git.set_index(folder, from) else {
        return report;
    };
    let line =
        format!("its index could not be set back to {from}: {why}; it stands at the resolved tree {folder_tree}");
    Report { lines: report.lines.into_iter().chain([line]).collect(), ..report }
}
