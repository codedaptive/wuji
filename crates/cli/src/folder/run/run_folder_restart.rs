use wuji_system::System;
use std::path::Path;

use folders::{restart_zone_waiting, Folders};
use wuji_api::GitRepo;
use gitio::Git;
use verbs::config::{with_receipts, Config};
use verbs::context::{repository_error, repository_report};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{ExitCode, OutValue, Report};
use verbs::zone_pause::refuse_if_paused;
use wuji_types::{FolderError, LockName, RestartZone, Restarted};

use super::resolve_start::resolve_start;
use crate::folder::own_folder_gone;
use verbs::folder::folder_error_report;
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub(super) fn run_folder_restart(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    zone: &str,
    start: &str,
    paths: &[String],
) -> Report {
    if let Ok(folder) = crate::folder_context_at(cwd) {
        if let Err(report) = crate::record_for_verb(VERB, &folder) {
            return report;
        }
    }
    let origin_branch = match config.require_origin_branch(VERB) {
        Ok(branch) => branch,
        Err(refusal) => return refusal,
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let key = context.args.key.as_deref();
    let lock_key = op_key(key, "folder-restart", &common.join(zone), &[]);
    let lock = LockName::Join(zone.into());
    with_op_log(&git, &common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &lock_key, context.join_wait(), &wait_notice, VERB, None, || {
            refuse_if_paused(&git, &Folders::new(&git, log, &System), &System, VERB, zone, "nothing changed")?;
            let start = resolve_start(&git, start)?;
            let restarted = with_receipts(config, |receipts| {
                let request = RestartZone {
                    zone,
                    start: &start,
                    origin_branch,
                    paths,
                    actor: &context.actor,
                    key,
                    protected: &context.protected,
                    receipts: receipts.0,
                };
                restart_zone_waiting(&git, log, &System, &request, folder_wait(context.folders_wait))
            })
            .map_err(|error| {
                if let FolderError::Git(git) = &error {
                    if let Some(gone) =
                        git.is_no_folder().and_then(|own| own_folder_gone(VERB, &error, own, Vec::new()))
                    {
                        return gone;
                    }
                }
                let mut report = folder_error_report("restart", &error);
                match error {
                    FolderError::Plan(plan) => {
                        report.lines = vec![plan.reason, "nothing changed".into()];
                        report.next = "ccwuji status".into();
                    }
                    FolderError::NotSaved { .. } => report.lines.push("nothing changed".into()),
                    _ => {}
                }
                report
            })?;
            Ok(restart_report(zone, restarted))
        }))
    })
    .unwrap_or_else(|report| report)
}

fn restart_report(zone: &str, restarted: Restarted) -> Report {
    let Restarted { old_tip, kept_ref, new_base, op_id } = restarted;
    Report {
        verb: VERB.into(),
        exit: ExitCode::Done,
        outcome: "restarted".into(),
        lines: vec![
            format!("kept the old tip {old_tip} at {kept_ref}"),
            format!("restarted zone {zone} at new base {new_base}"),
        ],
        owner: None,
        next: "ccwuji status".into(),
        fields: vec![
            ("zone".into(), OutValue::Text(zone.into())),
            ("old_tip".into(), OutValue::Text(old_tip.to_string())),
            ("kept_ref".into(), OutValue::Text(kept_ref)),
            ("new_base".into(), OutValue::Text(new_base.to_string())),
            ("op_id".into(), OutValue::Text(op_id)),
        ],
    }
}
