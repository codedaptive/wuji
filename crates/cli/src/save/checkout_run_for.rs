use gitio::Git;
use verbs::config::snapshot_settings_for;
use verbs::context::FolderContext;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_types::CheckoutRecord;

use super::{checkout_branch_lock, checkout_lock, checkout_target};
use crate::join::RequestRun;
use crate::shell::ShellContext;

pub(crate) fn checkout_run_for<'a>(
    context: &'a ShellContext,
    folder: &'a FolderContext,
    record: &CheckoutRecord,
    verb: &str,
) -> Result<RequestRun<'a>, Report> {
    let Some(config) = &context.config else {
        return Err(failure_report(verb, &format!("{verb} runs with the Wuji config, and the shell gave it none")));
    };
    Ok(RequestRun {
        git: Git::new(&folder.toplevel),
        folder,
        folders_wait: context.folders_wait,
        config,
        settings: snapshot_settings_for(config),
        target: checkout_target(record),
        request_ref: record.branch.clone(),
        lock: checkout_lock(record),
        own_lock: Some(checkout_branch_lock(record)),
        key: op_key(context.args.key.as_deref(), verb, &folder.toplevel, &[]),
    })
}
