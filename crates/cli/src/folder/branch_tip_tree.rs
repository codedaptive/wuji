//! branch_tip_tree: the tree of a folder's branch tip, the tree `ccwuji folder remove` compares the folder's own
//! tree with to say whether its work is saved (SPEC-cli 05, as status reads saved, SPEC-cli 02).
//! No unit test: it runs git; the integration test crates/cli/tests/folder_runs/run_folder_remove_tests.rs covers it
//! through the binary: a present request whose branch is gone refused with missing_branch_report, and saved read
//! against the branch tip (a request whose files equal only its last snapshot refused as unsaved).

use gitio::Git;
use wuji_api::GitObjects;
use wuji_types::{FolderKind, Oid};

use verbs::report::{failure_report, Report};
use crate::status::{branchless_request_line, progress_branch, ref_tip};

/// The tree of refs/heads/<progress_branch(zone, request, kind)>: the request branch, or attempt k's try branch.
/// The tip is read with status's ref_tip: a missing branch is missing_branch_report for `verb`; a name the plan
/// refuses is failure_report branchless_request_line; a ref git cannot read is failure_report "git could not read
/// <ref>", and a tip git cannot read as a commit "git could not read the commit at <ref>". Reads only: it moves no ref.
pub fn branch_tip_tree(git: &Git, zone: &str, request: &str, kind: FolderKind, verb: &str) -> Result<Oid, Report> {
    let branch = progress_branch(zone, request, kind)
        .map_err(|_| failure_report(verb, &branchless_request_line(request, zone)))?;
    let refname = format!("refs/heads/{branch}");
    let tip = ref_tip(git, &refname, false, verb)?;
    git.commit_info(&tip)
        .map(|info| info.tree)
        .map_err(|_| failure_report(verb, &format!("git could not read the commit at {refname}")))
}
