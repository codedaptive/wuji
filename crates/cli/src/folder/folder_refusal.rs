//! The exit code and next step of a `ccwuji folder` that folders refused, by the error's variant (and, for
//! NotAFolder, whether the folder is the verb's own). Its why lines are folder_error_why_for's; folders' own
//! Display text is never printed, as it names steps that are not cli commands.

use wuji_types::FolderError;

use super::step_refused_next;
use verbs::report::{next_word, ExitCode, OWN_NOT_A_FOLDER_NEXT};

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
        FolderError::NotAFolder { .. } if own_folder => OWN_NOT_A_FOLDER_NEXT,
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
        FolderError::RemovedMeanwhile { .. } => {
            "nothing to do: the folder is gone; ccwuji disk lists the folders that stand"
        }
        FolderError::RemovedRefsLeft { .. } => {
            "nothing to do now: the branch and its snapshot ref are left with their work"
        }
        FolderError::ExtraRefRefused { .. } => "repeat without that ref",
    };
    Some((ExitCode::Refused, next.to_string()))
}
