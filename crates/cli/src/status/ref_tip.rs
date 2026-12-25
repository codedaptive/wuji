//! ref_tip: the tip of one full ref, or the cli's refusal when it is absent or unreadable; status's read_tips and
//! folder's branch_tip_tree read a branch through it.
//! No unit test: it runs git; missing_branch_report_tests covers the refusal it gives. The integration tests cover it
//! through the binary: crates/cli/tests/status_need_runs (the status tests, via read_tips) and
//! crates/cli/tests/folder_runs/run_folder_remove_tests.rs (a request whose branch is gone, via branch_tip_tree).

use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::Oid;

use super::missing_branch_report;
use verbs::report::{failure_report, Report};

/// The tip of the full ref `refname`. An absent ref is missing_branch_report for `verb` (`zone` says whose branch it
/// is); a ref git cannot read is failure_report "git could not read <ref>". Reads only: it moves no ref.
pub fn ref_tip(git: &Git, refname: &str, zone: bool, verb: &str) -> Result<Oid, Report> {
    git.read_ref(refname)
        .map_err(|_| failure_report(verb, &format!("git could not read {refname}")))?
        .ok_or_else(|| missing_branch_report(verb, refname, zone))
}
