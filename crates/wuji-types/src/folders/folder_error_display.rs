use std::fmt;

use crate::Oid;

use super::attempt_refs_left_text::attempt_refs_left_text;
use super::attempts_remain_text::attempts_remain_text;
use super::folder_text::folder_text;
use super::not_removed_unsaved_text::not_removed_unsaved_text;
use super::orphan_error_text::orphan_error_text;
use super::partly_removed_text::partly_removed_text;
use super::FolderError;

impl fmt::Display for FolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FolderError::Plan(e) => write!(f, "{e}"),
            FolderError::Record { path, error } => write!(f, "{}: {error}", path.display()),
            FolderError::Git(e) => write!(f, "{e}"),
            FolderError::Oplog(e) => write!(f, "{e}"),
            FolderError::Lock(e) => write!(f, "folders lock: {e}"),
            FolderError::BelowFloor(e) => write!(f, "folder not made: {e}"),
            FolderError::DiskProbe { path, reason } => {
                write!(f, "cannot read free disk at {}: {reason}", path.display())
            }
            FolderError::DifferentFolder { path, existing } => write!(
                f,
                "{} is already {}; remove it or choose another path",
                path.display(),
                folder_text(existing)
            ),
            FolderError::NotAFolder { path, reason } => {
                write!(f, "{} is not a Wuji folder: {reason}", path.display())
            }
            FolderError::RemovedMeanwhile { folder } => write!(
                f,
                "{}: the folder was removed before this run's checkout; nothing changed",
                folder.display()
            ),
            FolderError::BranchCheckedOut { branch, path } => {
                write!(f, "branch {branch} is already checked out at {}", path.display())
            }
            FolderError::BranchExists { branch } => write!(
                f,
                "branch {branch} already exists at another commit or was not made by Wuji at this one; \
                 the folder was not made"
            ),
            FolderError::ZoneBranchMissing { branch } => write!(f, "zone branch {branch} does not exist"),
            FolderError::ParentMissing { parent } => write!(f, "{parent} does not exist"),
            FolderError::CheckoutFolder { path } => write!(
                f,
                "{} is a Wuji checkout, which has no zone, request or attempt",
                path.display()
            ),
            FolderError::RequestBranchMissing { branch } => {
                write!(f, "request branch {branch} does not exist; make the request folder first")
            }
            FolderError::AttemptMissing { branch } => write!(
                f,
                "no attempt branch {branch}; nothing changed; if keep already ran, the request branch holds the kept \
                 attempt; an attempt whose folder lost its branch cannot be kept: keep another attempt or drop them all"
            ),
            FolderError::AttemptsUnsaved { paths } => write!(
                f,
                "attempts {} are not marked saved; nothing changed",
                paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
            ),
            FolderError::AttemptsRemain { path, attempts } => f.write_str(&attempts_remain_text(path, attempts)),
            FolderError::OrphanAttempt { paths } => f.write_str(&orphan_error_text(paths, false)),
            FolderError::OrphanWithoutSnapshot { paths } => f.write_str(&orphan_error_text(paths, true)),
            FolderError::RequestMovedOn { branch, attempt } => write!(
                f,
                "request branch {branch} has commits attempt branch {attempt} does not hold; keeping {attempt} would \
                 drop them; nothing changed; next step: bring them into {attempt} or make the attempts again"
            ),
            FolderError::AttemptFolder { path, k } => write!(
                f,
                "{} is attempt {k}'s folder; remove takes request folders only; keep removes attempt folders; \
                 nothing changed",
                path.display()
            ),
            FolderError::NotSaved { path } => write!(
                f,
                "{} holds work that is not saved; the folder was not moved; next step: ccwuji save",
                path.display()
            ),
            FolderError::MoveRefused { path, paths } => write!(
                f,
                "{} was not moved: local changes are in the way at {}; nothing changed",
                path.display(),
                paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
            ),
            FolderError::BranchElsewhere { branch, at, old, new } => write!(
                f,
                "branch {branch} is at {}, neither the move's old tip {} nor its new tip {}",
                at.as_ref().map_or("no commit", Oid::as_str),
                old.as_str(),
                new.as_str()
            ),
            FolderError::NotRemovedUnsaved { path, refused, cap } => {
                f.write_str(&not_removed_unsaved_text(path, refused, *cap))
            }
            FolderError::NotJoined {
                path,
                branch,
                zone_branch,
            } => write!(
                f,
                "{} was not removed: branch {branch} is not contained in {zone_branch}; next step: ccwuji join",
                path.display()
            ),
            FolderError::NotOnParent { path, branch, parent } => write!(
                f,
                "branch {branch} of {} is not contained in {parent}, and its changes are not on it",
                path.display()
            ),
            FolderError::PartlyRemoved { path, left } => f.write_str(&partly_removed_text(path, left)),
            FolderError::ZoneFolder { path, zone } => write!(
                f,
                "{} is the zone folder for zone {zone}; remove takes request folders only; nothing changed",
                path.display()
            ),
            FolderError::RefMoved { refname, at } => write!(
                f,
                "ref {refname} moved while it was being deleted (now at {}); nothing was deleted; run again",
                at.as_ref().map_or("no commit", Oid::as_str)
            ),
            FolderError::AttemptRefsLeft { moved, at, removed } => {
                f.write_str(&attempt_refs_left_text(moved, at.as_ref(), removed))
            }
            FolderError::RemovedRefsLeft { path, branch, moved, at } => write!(
                f,
                "{} was removed, but ref {moved} moved (now at {}) before branch {branch} and its snapshot ref were \
                 deleted; both are left as they are; the work they hold is in the zone; next step: none needed now; \
                 the harness's ref sweep deletes both once nothing holds the branch",
                path.display(),
                at.as_ref().map_or("no commit", Oid::as_str)
            ),
            FolderError::ExtraRefRefused { refname, reason } => write!(
                f,
                "extra ref {refname} {reason}; sweep_refs deletes no ref under refs/heads/, refs/wuji/ (but \
                 refs/wuji/dropped/) or refs/remotes/, nor a protected one; nothing was swept"
            ),
            FolderError::FolderUnreachable { path, why } => write!(
                f,
                "{} cannot be reached: {why}; nothing changed; next step: reach the volume it was on, then repeat",
                path.display()
            ),
            FolderError::StepRefused { why } => write!(f, "refused by its step: {why}"),
            FolderError::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}
