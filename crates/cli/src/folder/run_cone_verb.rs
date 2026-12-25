use std::path::Path;

use gitio::Git;
use verbs::context::{context_report, ContextError, FolderContext};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::Report;
use wuji_types::{ConeSet, ListedRecord};

use super::{cone_not_a_folder, folder_kind_refusal, widen_narrow_report};
use crate::lock::{join_lock_of, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub(crate) fn run_cone_verb(
    context: &ShellContext,
    cwd: &Path,
    path: &Path,
    sub: &str,
    act: &dyn Fn(&Git, &FolderContext) -> Result<ConeSet, Report>,
) -> Report {
    let folder = match crate::folder_context_at(&cwd.join(path)) {
        Ok(folder) => folder,
        Err(ContextError::NotAFolder { toplevel }) => {
            return cone_not_a_folder(sub, &toplevel, "the worktree has no Wuji record", None)
        }
        Err(error) => return context_report(VERB, &error),
    };
    if let ListedRecord::Folder(record) = &folder.record {
        if let Some(report) = folder_kind_refusal(sub, &folder.toplevel, record) {
            return report;
        }
    }
    let git = Git::new(&folder.toplevel);
    let key = op_key(context.args.key.as_deref(), &format!("folder-{sub}"), &folder.toplevel, &[]);
    let lock = match join_lock_of(VERB, &folder.record) {
        Ok(lock) => lock,
        Err(refusal) => return refusal,
    };
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            Ok(widen_narrow_report(sub, &folder.toplevel, &act(&git, &folder)?))
        }))
    })
    .unwrap_or_else(|report| report)
}
