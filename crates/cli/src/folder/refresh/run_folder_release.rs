use std::path::Path;

use ::join::{paused_join, release_partners_settling};
use folders::{attempts_left, Folders};
use gitio::Git;
use verbs::config::{snapshot_settings_for, with_receipts, Config};
use verbs::context::context_report;
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{
    failure_report, hooked_commit_refusal_report, snapshot_step_failure, with_moved_first, with_settled, Holder,
    Report,
};
use verbs::request_base::{base_read_report, read_request_base, recorded_base_of, request_base_of};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{request_branch, FolderError, LockName, ReleaseAnswer, SaveError, SaveRule, Settled, SnapshotTarget};

use crate::folder::{
    folder_kind_refusal, move_folder_with_config, own_folder_gone, release_paths_refused_next, release_paused_report,
    release_report,
};
use verbs::folder::folder_error_report;
use crate::join::{
    finish_pending_move, join_refusal_report, move_refusal_report, moved_before, rewrite_record_to,
    save_from_formatted, RequestRun,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::{paths_refused_report, request_of_target, rewritten_base_line, save_rule_for};
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "folder";

const NOTHING_MOVED: &str =
    "no save commit was written, the branch did not move and nothing was released; the snapshot ref may have moved";

pub fn run_folder_release(context: &ShellContext, config: &Config, cwd: &Path, path: &Path) -> Report {
    let folder = match crate::folder_context_at(&cwd.join(path)) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let record = match record_for_verb(VERB, &folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    if let Some(report) = folder_kind_refusal("release", &folder.toplevel, record) {
        return report;
    }
    let (zone, Some(request)) = (record.zone.clone(), record.request.clone()) else {
        return failure_report(VERB, "this folder's record names no request");
    };
    let branch = match request_branch(&zone, &request) {
        Ok(branch) => branch,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    let run = RequestRun {
        git: Git::new(&folder.toplevel).with_merge_rules(config.merge_rules()),
        folder: &folder,
        folders_wait: context.folders_wait,
        config,
        settings: snapshot_settings_for(config),
        target: SnapshotTarget::Request { zone: zone.clone(), request, attempt: None, actor: context.actor.clone() },
        request_ref: format!("refs/heads/{branch}"),
        lock: LockName::Join(zone),
        own_lock: None,
        key: op_key(context.args.key.as_deref(), "folder-release", &folder.toplevel, &[]),
    };
    let rule = save_rule_for(record, config.save_refuse.as_deref(), &[]);
    with_op_log(&run.git, &run.folder.common, |log| {
        note_recovered(locked_act_waiting(log, &run.lock, &run.key, context.join_wait(), &wait_notice, VERB, None, || {
            release(&run, log, &rule)
        }))
    })
    .unwrap_or_else(|report| report)
}

fn release<L: LogOps>(run: &RequestRun, log: &L, rule: &SaveRule) -> Result<Report, Report> {
    let (git, folder) = (&run.git, run.folder);
    let (zone, request, actor) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
    let failed = |why: String| failure_report(VERB, &why);
    if paused_join(&System, &folder.git_dir).map_err(|error| failed(error.to_string()))?.is_some() {
        return Err(release_paused_report(&folder.toplevel));
    }
    let attempts = attempts_left(git, zone, request).map_err(|error| failed(error.to_string()))?;
    if !attempts.is_empty() {
        let remain = FolderError::AttemptsRemain { path: folder.toplevel.clone(), attempts };
        return Err(folder_error_report("release", &remain));
    }
    let (_, finish_written) = finish_pending_move(run, log, VERB, &[], &|error| {
        snapshot_step_failure(VERB, &error, None, Holder::Request, Some(&folder.toplevel))
    })?;
    let recorded = read_request_base(&Folders::new(git, log, &System), &System, folder).map_err(|error| {
        let earlier = moved_before(false, finish_written, &run.request_ref).into_iter().collect();
        base_read_report(VERB, &folder.toplevel, earlier, error)
    })?;
    if recorded.partners.is_empty() {
        return Ok(with_settled(release_report(request, &ReleaseAnswer::NotOnPartners, None), &[], "zone"));
    }
    let moved = save_work(run, log, rule, finish_written)?;
    let moved = moved.as_deref();
    let base = request_base_of(&recorded);
    let Settled { answer, settled } = with_receipts(run.config, |receipts| {
        release_partners_settling(git, log, &System, &run.request_ref, &base, actor, receipts)
    })
    .map_err(|error| join_refusal_report(VERB, &error, moved, Holder::Request, Some(&folder.toplevel)))?;
    if let ReleaseAnswer::Released { from, to, base } = &answer {
        let done = format!("released: {} moved from {from} to {to}, replayed onto {}", run.request_ref, base.base);
        let (onto, before) = (recorded_base_of(base), with_moved_first(moved, Vec::new()));
        let line = rewrite_record_to(run, &System, VERB, Ok(Some(onto)), &before, Some(&done))?
            .then(|| rewritten_base_line(&folder.toplevel, &base.base));
        move_folder_with_config(git, log, run.config, &folder.toplevel, from, to, None, actor, run.folders_wait)
            .map_err(|error| {
                let earlier = with_moved_first(moved, [done.clone()].into_iter().chain(line).collect());
                own_folder_gone(VERB, &error, &folder.toplevel, earlier).unwrap_or_else(|| Report {
                    verb: VERB.to_string(),
                    ..move_refusal_report(&error, vec![done], moved, Holder::Request)
                })
            })?;
    }
    Ok(with_settled(release_report(request, &answer, moved), &settled, "zone"))
}

fn save_work<L: LogOps>(
    run: &RequestRun,
    log: &L,
    rule: &SaveRule,
    finish_written: bool,
) -> Result<Option<String>, Report> {
    let (_, request, _) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
    let subject = format!("{request}: work saved at release");
    let (saved, _, written) = save_from_formatted(&run.git, log, &run.target, &subject, &run.settings, rule)
        .map_err(|(error, written)| {
            let moved = moved_before(false, finish_written || written, &run.request_ref);
            match error {
                SaveError::Snapshot(error) => {
                    snapshot_step_failure(VERB, &error, moved.as_deref(), Holder::Request, Some(&run.folder.toplevel))
                }
                SaveError::HookRefused(refusal) => {
                    let report = hooked_commit_refusal_report(VERB, &refusal, NOTHING_MOVED);
                    Report { lines: with_moved_first(moved.as_deref(), report.lines), ..report }
                }
                SaveError::PathsRefused { paths } => Report {
                    next: release_paths_refused_next(&run.folder.toplevel),
                    ..paths_refused_report(VERB, &paths, moved.as_deref())
                },
            }
        })?;
    Ok(moved_before(saved.outcome.written, finish_written || written, &run.request_ref))
}
