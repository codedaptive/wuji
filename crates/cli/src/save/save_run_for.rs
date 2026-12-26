use gitio::Git;
use wuji_types::{attempt_branch, request_branch, FolderKind};

use super::{request_of_target, snapshot_target_for};
use verbs::config::snapshot_settings_for;
use crate::join::RequestRun;
use verbs::lock::lock_name_for;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use crate::record_for_verb;
use crate::shell::ShellContext;

pub fn save_run_for<'a>(context: &'a ShellContext, verb: &str) -> Result<RequestRun<'a>, Report> {
    let Some(folder) = &context.folder else {
        return Err(failure_report(verb, &format!("{verb} runs in its folder, and the shell gave it none")));
    };
    let Some(config) = &context.config else {
        return Err(failure_report(verb, &format!("{verb} runs with the Wuji config, and the shell gave it none")));
    };
    let record = record_for_verb(verb, folder)?;
    let Some(target) = snapshot_target_for(record, &context.actor) else {
        return Err(failure_report(verb, "this folder's record names no request; actor_for refuses a zone folder"));
    };
    let (zone, request, _) = request_of_target(&target, &folder.toplevel, verb)?;
    let branch = match record.kind {
        FolderKind::Attempt(k) => attempt_branch(zone, request, k),
        FolderKind::Request | FolderKind::Zone => request_branch(zone, request),
    }
    .map_err(|error| failure_report(verb, &format!("the folder's branch name cannot be formed: {}", error.reason)))?;
    let Some(lock) = lock_name_for(context.args.verb.lock, zone) else {
        let what = format!("the verb table gives {verb} no lock; {verb} moves a ref and needs join-<zone>");
        return Err(failure_report(verb, &what));
    };
    Ok(RequestRun {
        git: Git::new(&folder.toplevel),
        folder,
        folders_wait: context.folders_wait,
        config,
        settings: snapshot_settings_for(config),
        target,
        request_ref: format!("refs/heads/{branch}"),
        lock,
        own_lock: None,
        key: op_key(context.args.key.as_deref(), verb, &folder.toplevel, &[]),
    })
}
