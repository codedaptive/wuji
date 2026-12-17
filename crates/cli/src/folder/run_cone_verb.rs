//! run_cone_verb: what `ccwuji folder widen` and `ccwuji folder narrow` share: the folder at a path read, a kind they
//! do not take refused, then their folders call under the zone's join lock after recover, and their report.
//! No sibling test: it reads the folder with git and takes a real lock; folder_kind_refusal_tests,
//! cone_not_a_folder_tests and widen_narrow_report_tests cover its decisions. The integration test
//! crates/cli/tests/folder_runs/run_folder_widen_narrow_tests.rs covers it through the binary: a request folder
//! widened then narrowed with no need line written, a path not in the repository refused with nothing changed, and
//! widen and narrow of a plain worktree refused as not-a-folder
//! (narrow_of_a_plain_worktree_is_not_a_folder_owned_by_whoever_gave_the_path).

use std::path::Path;

use folders::ConeSet;
use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{cone_not_a_folder, folder_kind_refusal, widen_narrow_report};
use crate::context::{context_report, read_folder_context, ContextError, FolderContext};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::Report;
use crate::shell::ShellContext;

const VERB: &str = "folder";

/// `path` is taken from `cwd` when relative and read as the folder whose worktree holds it (read_folder_context; its
/// error is context_report's, except a worktree with no Wuji record, which is cone_not_a_folder's of its top with no
/// kind, as no record was read).
/// A kind `sub` does not take is folder_kind_refusal's. Under join-<zone> after recover
/// (locked_act_waiting), keyed by --key or op_key("folder-<sub>", the folder): `act` with a git at the folder's top, its Err
/// returned as it is, then widen_narrow_report of the cone it answers.
pub(crate) fn run_cone_verb(
    context: &ShellContext,
    cwd: &Path,
    path: &Path,
    sub: &str,
    act: &dyn Fn(&Git, &FolderContext) -> Result<ConeSet, Report>,
) -> Report {
    let folder = match read_folder_context(&cwd.join(path)) {
        Ok(folder) => folder,
        Err(ContextError::NotAFolder { toplevel }) => {
            return cone_not_a_folder(sub, &toplevel, "the worktree has no Wuji record", None)
        }
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(report) = folder_kind_refusal(sub, &folder.toplevel, &folder.record) {
        return report;
    }
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), &format!("folder-{sub}"), &folder.toplevel, &[]);
    let lock = LockName::Join(folder.record.zone.clone());
    locked_act_waiting(&git, &folder.common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, || {
        Ok(widen_narrow_report(sub, &folder.toplevel, &act(&git, &folder)?))
    })
    .unwrap_or_else(|report| report)
}
