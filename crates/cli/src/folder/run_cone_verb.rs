use std::path::Path;

use folders::ConeSet;
use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::{cone_not_a_folder, folder_kind_refusal, widen_narrow_report};
use crate::context::{context_report, read_folder_context, ContextError, FolderContext};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::Report;
use crate::shell::ShellContext;

const VERB: &str = "folder";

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
    locked_act_waiting(&git, &folder.common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, None, || {
        Ok(widen_narrow_report(sub, &folder.toplevel, &act(&git, &folder)?))
    })
    .unwrap_or_else(|report| report)
}
