use folders::plan::request_branch;
use gitio::Git;
use snapshot::SnapshotTarget;

use super::{attempt_refusal, RequestRun};
use crate::args::no_arguments_report;
use crate::config::snapshot_settings_for;
use crate::lock::lock_name_for;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

pub fn request_run_for<'a>(context: &'a ShellContext, verb: &str) -> Result<RequestRun<'a>, Report> {
    let args = &context.args;
    if let Some(usage) = no_arguments_report(verb, &args.rest, args.json).filter(|_| verb != "join") {
        return Err(usage);
    }
    if let Some(refusal) = context.folder.as_ref().and_then(|folder| attempt_refusal(verb, &folder.record)) {
        return Err(refusal);
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = format!("{verb} runs with its folder and the Wuji config, and the shell gave it neither");
        return Err(failure_report(verb, &what));
    };
    let Some(request) = folder.record.request.as_deref() else {
        return Err(failure_report(verb, "this folder's record names no request"));
    };
    let zone = folder.record.zone.as_str();
    let branch = request_branch(zone, request).map_err(|error| failure_report(verb, &error.to_string()))?;
    let Some(lock) = lock_name_for(args.verb.lock, zone) else {
        return Err(failure_report(verb, &format!("{verb}'s verb entry names no lock")));
    };
    let (zone, request, actor) = (zone.to_string(), request.to_string(), context.actor.clone());
    Ok(RequestRun {
        git: Git::new(&folder.toplevel).with_merge_rules(config.merge_rules()),
        folder,
        folders_wait: context.folders_wait,
        config,
        settings: snapshot_settings_for(config),
        target: SnapshotTarget { zone, request, attempt: None, actor },
        request_ref: format!("refs/heads/{branch}"),
        lock,
        key: op_key(args.key.as_deref(), verb, &folder.toplevel, &[]),
    })
}
