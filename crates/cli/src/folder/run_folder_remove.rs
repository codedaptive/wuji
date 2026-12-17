//! run_folder_remove: `ccwuji folder remove <path>`, a joined request folder removed with its branch and its snapshot
//! ref: saved when present, removed as gone when its files are gone, refused when it cannot be reached (SPEC-cli 05);
//! a folder_saved_state refusal for an attempt folder's unborn HEAD names the try branch (attempt_head_next).
//! With --drop, the folder found and its presence read here (refused here when unreachable) go to
//! run_folder_remove_drop, which answers.
//! No sibling test: it takes a real lock and runs git, the op log, snapshot and folders; folder_removed_report_tests,
//! with_set_aside_left_tests, set_aside_answer_tests, not_removed_report_tests, gone_unsaved_report_tests,
//! folder_refusal_tests and folder_error_why_tests cover its decisions. The integration tests in
//! crates/cli/tests/folder_runs/ cover it through the binary.
//! run_folder_remove_tests.rs: a joined, saved request folder removed with its branch and snapshot ref by a
//! folder-remove op of the actor, presence present; a joined request folder never saved removed; one whose last
//! snapshot is older than its join's folder move removed; a joined request folder deleted by hand removed as gone,
//! presence gone; one under a parent that refuses reading refused exit 3 as unreachable with nothing changed; unsaved
//! work, files equal to the last snapshot but not to the branch tip (unsaved), remaining attempts (next naming keep
//! and drop), a zone folder and an attempt folder with an unborn HEAD (next checking out the try branch) each refused
//! exit 3 with nothing removed; a present request whose branch is gone refused with missing_branch_report; a path
//! with no worktree refused exit 3 not-a-folder, owner this request, in JSON and plain.
//! remove_gone_held_tests.rs: a gone request folder whose last snapshot holds work its branch lacks refused exit 3 with
//! nothing changed, then removed by the --drop its next names, keeping the snapshot.
//! set_aside_remove_tests.rs: a clean removal leaves no set-aside folder, set_aside_left null; a failed deletion is
//! exit 0 with the set_aside_left line and object, next ccwuji sweep; a release that fails is the release's exit 5
//! with remove's line kept, the folder named, next `, then ccwuji sweep`. set_aside_refusal_tests.rs: a change only
//! git's status sees refused exit 5 on a first run and its repeat. remove_receipts_joined_tests.rs: a request joined
//! by content after a zone rewrite, with receipt paths, removed.
//! Integration tests to write (not written here): a file the snapshot cap refuses counts as unsaved,
//! naming the file and the cap; a request not joined, and a snapshot ref moved under the op, the cli's why and
//! next; a join-<zone> lock held by a live pid, exit 4.

use std::path::Path;

use folders::{folder_presence, remove_set_aside, FolderError, Presence};
use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{
    folder_error_owner, folder_error_report, folder_removed_report, gone_unsaved_report, not_removed_report,
    remove_saved_state, remove_target, run_folder_remove_drop, set_aside_locked,
};
use crate::config::{snapshot_settings_for, with_receipts, Config};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::{failure_report, ExitCode, Report, OWN_NOT_A_FOLDER_NEXT};
use crate::save::snapshot_target_for;
use crate::shell::ShellContext;

const VERB: &str = "folder";

pub fn run_folder_remove(context: &ShellContext, config: &Config, cwd: &Path, path: &Path, drop: bool) -> Report {
    let common = match Git::new(cwd).common_dir() {
        Ok(common) => common,
        Err(error) => return failure_report(VERB, &error.to_string()),
    };
    let git = Git::new(&common);
    let (entry, record) = match remove_target(&git, &cwd.join(path), not_a_folder) {
        Ok(found) => found,
        Err(report) => return report,
    };
    let presence = match folder_presence(&git, &entry) {
        Ok(Presence::Unreachable { why }) => {
            return folder_error_report("remove", &FolderError::FolderUnreachable { path: entry.path, why })
        }
        Ok(presence) => presence,
        Err(error) => return folder_error_report("remove", &error),
    };
    if drop {
        return run_folder_remove_drop(context, config, &git, &common, entry, &record, presence);
    }
    let present = presence == Presence::Present;
    let folder = entry.path;
    let settings = snapshot_settings_for(config);
    let actor = &context.actor;
    let key = op_key(context.args.key.as_deref(), "folder-remove", &folder, &[]);
    let lock = LockName::Join(record.zone.clone());
    set_aside_locked(&git, &common, &lock, &key, VERB, false, || {
        let target = snapshot_target_for(&record, actor);
        let (saved, refused) = remove_saved_state(&git, &folder, target.as_ref(), record.kind, present, &settings)?;
        let wait = context.folders_wait;
        let (removed, set_aside) = with_receipts(config, |receipts| {
            locked_act_waiting(&git, &common, &LockName::Folders, &key, wait, &KillPidProbe, VERB, || {
                remove_set_aside(
                    &git,
                    &folder,
                    saved,
                    &refused,
                    Some(settings.cap_bytes),
                    receipts.0,
                    actor,
                    &KillPidProbe,
                    wait,
                )
                .map_err(|error| match (&error, &record.request) {
                    (FolderError::NotRemovedUnsaved { .. }, Some(request)) if !present => {
                        gone_unsaved_report(&folder, &record.zone, request)
                    }
                    _ => not_removed_report("remove", &error),
                })
            })
        })?;
        Ok((folder_removed_report(&folder, &record, &removed), set_aside))
    })
}

/// Exit 3 "not-a-folder": nothing at `path` is a folder Wuji made, for `reason`; nothing was removed. The owner is
/// folder_error_owner's for a NotAFolder of its own folder: this request. The next is OWN_NOT_A_FOLDER_NEXT, as
/// folder_refusal gives for that refusal: never a folder remove, since remove met it.
fn not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing was removed".to_string()],
        owner: folder_error_owner(
            &FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() },
            true,
        ),
        next: OWN_NOT_A_FOLDER_NEXT.to_string(),
        fields: Vec::new(),
    }
}
