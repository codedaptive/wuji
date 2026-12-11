//! The exit code and next step of a `ccwuji folder` that folders refused, by the error's variant (and, for
//! NotAFolder, whether the folder is the verb's own). Its why lines are folder_error_why_for's; folders' own
//! Display text is never printed, as it names steps that are not cli commands.

use folders::FolderError;

use super::step_refused_next;
use crate::report::{next_word, ExitCode};

/// None for Lock, Git, Oplog and DiskProbe: those are reported as every cli verb reports them (lock_report,
/// failure_report). Io is Failure (exit 5), its next a repeat of the same command. StepRefused is Failure (exit 5)
/// too, its next step_refused_next's: its step is git refusing the teardown, the same event as that step's own Git
/// error. Every other variant is Refused (exit 3) with one next step for the harness: a command the harness runs with
/// its placeholders filled in (each verb it names that needs `--actor` carries `--actor <name>`), or the step in words
/// when none does.
/// No next is aimed at an agent; placeholders such as `<k>` and `<name>` are printed as written. FolderUnreachable's
/// path goes into its git worktree unlock as a fill-in word (report::next_word), so the printed next shows it as one
/// shell word and --json shows it raw.
/// `own_folder` (the verb's own request or attempt folder, as folder_error_owner takes it) changes NotAFolder alone:
/// its own folder is no longer one Wuji can use, so the next is a new request folder from the zone coordinator, never
/// a folder remove (remove itself meets this refusal); a path in the way of a folder being made keeps the
/// choose-another-path next. Every other variant ignores it.
pub fn folder_refusal(error: &FolderError, own_folder: bool) -> Option<(ExitCode, String)> {
    let next = match error {
        FolderError::Lock(_) | FolderError::Git(_) | FolderError::Oplog(_) | FolderError::DiskProbe { .. } => {
            return None
        }
        FolderError::Io { .. } => {
            return Some((ExitCode::Failure, "repeat the same command".to_string()))
        }
        FolderError::StepRefused { .. } => return Some((ExitCode::Failure, step_refused_next())),
        // SPEC-cli 05 folder remove, Unreachable: a volume that came back under another identity is the operator's
        // by hand, since Wuji never takes an unreachable folder as gone.
        FolderError::FolderUnreachable { path, .. } => {
            let path = next_word(&path.display().to_string());
            return Some((
                ExitCode::Refused,
                format!(
                    "reach the volume it was on, then repeat; if it was deleted from a volume that came back under \
                     another identity, unlock and prune it by hand (git worktree unlock {path}, git worktree prune) \
                     and the next ccwuji sweep --actor <name> deletes its joined branch"
                ),
            ));
        }
        FolderError::Plan(_) => "repeat with names and paths the folder plan takes",
        FolderError::Record { .. } => {
            "make the folder again at another path with ccwuji folder zone <zone> <path> --actor <name> or ccwuji \
             folder request <zone> <request> <path> --paths <path>... --actor <name>"
        }
        FolderError::BelowFloor(_) => "free disk space until it is over the floor, then repeat",
        FolderError::DifferentFolder { .. } => "choose another path for the folder, then repeat",
        FolderError::NotAFolder { .. } if own_folder => "ask the zone coordinator for a new request folder",
        FolderError::NotAFolder { .. } => {
            "choose another path, or move what is at that path out of the way, then repeat"
        }
        FolderError::BranchCheckedOut { .. } => {
            "use the folder that has the branch checked out, or remove it, then repeat"
        }
        FolderError::BranchExists { .. } => "choose another request name, then repeat",
        FolderError::ZoneBranchMissing { .. } => {
            "ccwuji folder zone <zone> <path> --start <commit> --actor <name>, then repeat"
        }
        FolderError::RequestBranchMissing { .. } => {
            "ccwuji folder request <zone> <request> <path> --paths <path>... --actor <name>, then repeat"
        }
        FolderError::AttemptMissing { .. } => {
            "ccwuji folder keep <k> --actor <name> with an attempt that exists, or ccwuji folder drop --actor <name>"
        }
        FolderError::AttemptsUnsaved { .. } => "repeat once each listed attempt's work is saved",
        FolderError::AttemptsRemain { .. } => {
            "ccwuji folder keep <k> --actor <name> or ccwuji folder drop --actor <name>, run in the request's folder"
        }
        // Only met when a try branch vanished after remake_orphans ran in this same command.
        FolderError::OrphanAttempt { .. } => "repeat the same command",
        FolderError::OrphanWithoutSnapshot { .. } => {
            "copy out anything wanted from the listed folders, remove each by hand, then repeat"
        }
        FolderError::RequestMovedOn { .. } => {
            "bring the request branch's commits into the attempt, or make the attempts again, then repeat"
        }
        FolderError::AttemptFolder { .. } => {
            "after keep or drop, run ccwuji folder remove <path> --actor <name> with the request's own folder as <path>"
        }
        FolderError::NotSaved { .. } | FolderError::NotRemovedUnsaved { .. } => {
            "repeat once the folder's work is saved"
        }
        FolderError::MoveRefused { .. } => "move the local changes at the listed paths out of the way, then repeat",
        FolderError::BranchElsewhere { .. } => {
            "read who moved the branch with ccwuji log --ref <full ref name>, then repeat"
        }
        FolderError::NotJoined { .. } => "repeat once the request has joined its zone",
        FolderError::ZoneFolder { .. } => {
            "leave the zone folder in place; ccwuji folder remove <path> --actor <name> takes request folders only"
        }
        FolderError::RefMoved { .. } | FolderError::AttemptRefsLeft { .. } => "repeat the same command",
        FolderError::RemovedRefsLeft { .. } => {
            "nothing to do now: the branch and its snapshot ref are left with their work"
        }
        FolderError::ExtraRefRefused { .. } => "repeat without that ref",
    };
    Some((ExitCode::Refused, next.to_string()))
}
