use wuji_system::System;
use std::path::Path;

use folders::{restart_zone_waiting, FolderError, RestartZone, Restarted};
use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::folder_error_report;
use super::resolve_start::resolve_start;
use crate::config::{with_receipts, Config};
use crate::context::{repository_error, repository_report};
use crate::lock::{folder_wait, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{ExitCode, OutValue, Report};
use crate::shell::ShellContext;
use crate::with_op_log;
use crate::zone_pause::refuse_if_paused;

const VERB: &str = "folder";

pub(super) fn run_folder_restart(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    zone: &str,
    start: &str,
    paths: &[String],
) -> Report {
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(error) => return repository_report(VERB, &repository_error(cwd, error)),
    };
    let key = context.args.key.as_deref();
    let lock_key = op_key(key, "folder-restart", &common.join(zone), &[]);
    locked_act_waiting(&git, &common, &LockName::Join(zone.into()), &lock_key, context.join_wait(), &KillPidProbe, VERB, None, || {
        refuse_if_paused(&git, VERB, zone, "nothing changed")?;
        let start = resolve_start(&git, start)?;
        let restarted = with_receipts(config, |receipts| {
            let request = RestartZone {
                zone,
                start: &start,
                origin_branch: &config.origin_branch,
                paths,
                actor: &context.actor,
                key,
                protected: &context.protected,
                receipts: receipts.0,
            };
            with_op_log(&git, &common, |log| {
                restart_zone_waiting(&git, log, &System, &request, folder_wait(context.folders_wait))
            })
        })
        .map_err(|error| {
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
