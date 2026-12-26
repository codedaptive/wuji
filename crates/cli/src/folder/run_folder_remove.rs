use std::path::Path;

use folders::{folder_presence, remove_set_aside};
use gitio::Git;
use verbs::config::{snapshot_settings_for, with_receipts, Config};
use verbs::lock::{locked_act_waiting, set_aside_lock_fault, NOTHING_SET_ASIDE};
use verbs::opkey::op_key;
use verbs::report::{failure_report, ExitCode, Holder, Report, OWN_NOT_A_FOLDER_NEXT};
use wuji_api::GitRepo;
use wuji_system::System;
use wuji_types::{FolderError, ListedRecord, LockName, Presence};

use super::{
    folder_error_owner, folder_error_report, folder_removed_report, gone_unsaved_report, listed_snapshot_target,
    record_name, removal_refused_report, remove_saved_state, remove_target, run_folder_remove_drop,
    run_folder_remove_force, set_aside_locked,
};
use crate::lock::{folder_wait, join_lock_of, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "folder";

pub fn run_folder_remove(
    context: &ShellContext,
    config: &Config,
    cwd: &Path,
    path: &Path,
    drop: bool,
    force: bool,
) -> Report {
    let common = match Git::new(cwd).common_dir() {
        Ok(common) => common,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    let git = Git::new(&common).with_merge_rules(config.merge_rules());
    with_op_log(&git, &common, |log| {
        let (entry, record) = match remove_target(&git, &cwd.join(path), not_a_folder) {
            Ok(found) => found,
            Err(report) => return report,
        };
        let presence = match folder_presence(&System, &entry) {
            Ok(Presence::Unreachable { why }) => {
                return folder_error_report("remove", &FolderError::FolderUnreachable { path: entry.path, why })
            }
            Ok(presence) => presence,
            Err(error) => return folder_error_report("remove", &error),
        };
        if force {
            return run_folder_remove_force(context, config, &git, log, entry, &record, presence);
        }
        if drop {
            return run_folder_remove_drop(context, config, &git, log, entry, &record, presence);
        }
        let origin = match &record {
            ListedRecord::Checkout(checkout) => checkout.parent.clone(),
            ListedRecord::Folder(_) => match config.require_origin_branch(VERB) {
                Ok(branch) => format!("refs/heads/{branch}"),
                Err(refusal) => return refusal,
            },
        };
        let present = presence == Presence::Present;
        let folder = entry.path;
        let settings = snapshot_settings_for(config);
        let actor = &context.actor;
        let key = op_key(context.args.key.as_deref(), "folder-remove", &folder, &[]);
        let lock = match join_lock_of(VERB, &record) {
            Ok(lock) => lock,
            Err(refusal) => return refusal,
        };
        set_aside_locked(log, &lock, &key, context.join_wait(), VERB, false, || {
            let target = listed_snapshot_target(&record, actor);
            let (saved, refused) = remove_saved_state(&git, &folder, target.as_ref(), present, &settings)?;
            let wait = context.folders_wait;
            let (removed, set_aside) = with_receipts(config, |receipts| {
                note_recovered(locked_act_waiting(
                    log,
                    &LockName::Folders,
                    &key,
                    wait,
                    &wait_notice,
                    VERB,
                    Some(NOTHING_SET_ASIDE),
                    || {
                        remove_set_aside(
                            &git,
                            log,
                            &System,
                            &folder,
                            saved,
                            &refused,
                            Some(settings.cap_bytes),
                            receipts.0,
                            &origin,
                            actor,
                            folder_wait(wait),
                        )
                        .map_err(|error| match &error {
                            FolderError::NotRemovedUnsaved { .. } if !present && target.is_some() => {
                                gone_unsaved_report(&folder, record_name(&record))
                            }
                            _ => set_aside_lock_fault(&error).unwrap_or_else(|| removal_refused_report(&record, &error)),
                        })
                    },
                ))
            })?;
            Ok((folder_removed_report(&folder, &record, &removed), set_aside))
        })
    })
}

fn not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing was removed".to_string()],
        owner: folder_error_owner(
            &FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() },
            true,
            Holder::Request,
        ),
        next: OWN_NOT_A_FOLDER_NEXT.to_string(),
        fields: Vec::new(),
    }
}
