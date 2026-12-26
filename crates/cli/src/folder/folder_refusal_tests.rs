// codechi:test zut

use std::path::PathBuf;

use wuji_types::{
    BelowFloor, FolderError, FolderKind, FolderRecord, GitError, LockError, Oid, OplogError, PlanError, RecordError,
    SweepEstimate,
};

use super::folder_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode};

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

fn path(text: &str) -> PathBuf {
    PathBuf::from(text)
}

fn refused(error: FolderError, next: &str) {
    assert_eq!(folder_refusal(&error, false), Some((ExitCode::Refused, next.to_string())), "{error:?}");
}

#[test]
fn lock_is_left_to_lock_report() {
    assert_eq!(folder_refusal(&FolderError::Lock(LockError::BadName("a b".to_string())), false), None);
}

#[test]
fn git_is_left_to_failure_report() {
    let git = GitError { args: vec!["worktree".to_string()], code: Some(128), stderr: "fatal".to_string() };
    assert_eq!(folder_refusal(&FolderError::Git(git), false), None);
}

#[test]
fn oplog_is_left_to_failure_report() {
    let oplog = OplogError::NotOpen { op_id: "op-1".to_string() };
    assert_eq!(folder_refusal(&FolderError::Oplog(oplog), false), None);
}

#[test]
fn disk_probe_is_left_to_failure_report() {
    let error = FolderError::DiskProbe { path: path("/w"), reason: "df failed".to_string() };
    assert_eq!(folder_refusal(&error, false), None);
}

#[test]
fn io_is_a_failure_whose_repeat_is_safe() {
    let error = FolderError::Io { path: path("/w/a"), source: std::io::Error::other("disk gone") };
    assert_eq!(
        folder_refusal(&error, false),
        Some((ExitCode::Failure, "repeat the same command".to_string()))
    );
}

#[test]
fn plan() {
    refused(
        FolderError::Plan(PlanError { reason: "bad name".to_string() }),
        "repeat with names and paths the folder plan takes",
    );
}

#[test]
fn record() {
    refused(
        FolderError::Record { path: path("/w/a"), error: RecordError { reason: "no kind".to_string() } },
        "make the folder again at another path with ccwuji folder zone <zone> <path> --actor <name> or ccwuji folder \
         request <zone> <request> <path> --paths <path>... --actor <name>",
    );
}

#[test]
fn below_floor() {
    let below = BelowFloor { free: 1, floor: 2, sweep: SweepEstimate { bytes: 0, reason: None } };
    refused(FolderError::BelowFloor(below), "free disk space until it is over the floor, then repeat");
}

#[test]
fn different_folder() {
    let existing = FolderRecord {
        kind: FolderKind::Zone,
        zone: "core".to_string(),
        request: None,
        base: oid('a'),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    };
    refused(
        FolderError::DifferentFolder { path: path("/w/a"), existing },
        "choose another path for the folder, then repeat",
    );
}

/// The verb's own folder that is not a Wuji folder is replaced by a new request folder; a path in the
/// way of a folder being made is moved or another path chosen.
#[test]
fn not_a_folder_next_by_whose_folder_it_is() {
    let rows = [
        (true, "ask the zone coordinator for a new request folder"),
        (false, "choose another path, or move what is at that path out of the way, then repeat"),
    ];
    for (own_folder, next) in rows {
        let error = FolderError::NotAFolder { path: path("/w/a"), reason: "no record".to_string() };
        assert_eq!(
            folder_refusal(&error, own_folder),
            Some((ExitCode::Refused, next.to_string())),
            "own_folder {own_folder}"
        );
    }
}

/// Only NotAFolder reads `own_folder`: another variant's next is the same either way.
#[test]
fn other_variants_ignore_own_folder() {
    let error = FolderError::BranchExists { branch: "wuji/fix-1".to_string() };
    let next = Some((ExitCode::Refused, "choose another request name, then repeat".to_string()));
    assert_eq!(folder_refusal(&error, true), next);
    assert_eq!(folder_refusal(&error, false), next);
}

#[test]
fn removed_meanwhile() {
    refused(
        FolderError::RemovedMeanwhile { folder: path("/w/fix") },
        "nothing to do: the folder is gone; ccwuji disk lists the folders that stand",
    );
}

#[test]
fn branch_checked_out() {
    refused(
        FolderError::BranchCheckedOut { branch: "zone/core".to_string(), path: path("/w/z") },
        "use the folder that has the branch checked out, or remove it, then repeat",
    );
}

#[test]
fn branch_exists() {
    refused(
        FolderError::BranchExists { branch: "req/core/fix-1".to_string() },
        "choose another request name, then repeat",
    );
}

#[test]
fn zone_branch_missing() {
    refused(
        FolderError::ZoneBranchMissing { branch: "zone/core".to_string() },
        "ccwuji folder zone <zone> <path> --start <commit> --actor <name>, then repeat",
    );
}

#[test]
fn checkout_parent_missing_and_checkout_folder() {
    refused(
        FolderError::ParentMissing { parent: "refs/heads/main".to_string() },
        "repeat once the parent branch exists",
    );
    refused(
        FolderError::CheckoutFolder { path: path("/w/a") },
        "widen, narrow or remove it, or run its own verbs",
    );
}

#[test]
fn request_branch_missing() {
    refused(
        FolderError::RequestBranchMissing { branch: "req/core/fix-1".to_string() },
        "ccwuji folder request <zone> <request> <path> --paths <path>... --actor <name>, then repeat",
    );
}

#[test]
fn attempt_missing() {
    refused(
        FolderError::AttemptMissing { branch: "try/core/fix-1/3".to_string() },
        "ccwuji folder keep <k> --actor <name> with an attempt that exists, or ccwuji folder drop --actor <name>",
    );
}

#[test]
fn attempts_unsaved() {
    refused(
        FolderError::AttemptsUnsaved { paths: vec![path("/w/tries/try-1")] },
        "repeat once each listed attempt's work is saved",
    );
}

#[test]
fn attempts_remain() {
    refused(
        FolderError::AttemptsRemain { path: path("/w/fix"), attempts: vec!["refs/heads/try/core/fix-1/1".to_string()] },
        "ccwuji folder keep <k> --actor <name> or ccwuji folder drop --actor <name>, run in the request's folder",
    );
}

#[test]
fn orphan_attempt() {
    refused(FolderError::OrphanAttempt { paths: vec![path("/w/tries/try-1")] }, "repeat the same command");
}

#[test]
fn orphan_without_snapshot() {
    refused(
        FolderError::OrphanWithoutSnapshot { paths: vec![path("/w/tries/try-1")] },
        "copy out anything wanted from the listed folders, remove each by hand, then repeat",
    );
}

#[test]
fn request_moved_on() {
    refused(
        FolderError::RequestMovedOn { branch: "req/core/fix-1".to_string(), attempt: "try/core/fix-1/2".to_string() },
        "bring the request branch's commits into the attempt, or make the attempts again, then repeat",
    );
}

#[test]
fn attempt_folder() {
    refused(
        FolderError::AttemptFolder { path: path("/w/tries/try-2"), k: 2 },
        "after keep or drop, run ccwuji folder remove <path> --actor <name> with the request's own folder as <path>",
    );
}

#[test]
fn not_saved() {
    refused(FolderError::NotSaved { path: path("/w/fix") }, "repeat once the folder's work is saved");
}

#[test]
fn move_refused() {
    refused(
        FolderError::MoveRefused { path: path("/w/fix"), paths: vec![path("src/a.rs")] },
        "move the local changes at the listed paths out of the way, then repeat",
    );
}

#[test]
fn branch_elsewhere() {
    refused(
        FolderError::BranchElsewhere { branch: "req/core/fix-1".to_string(), at: None, old: oid('a'), new: oid('b') },
        "read who moved the branch with ccwuji log --ref <full ref name>, then repeat",
    );
}

#[test]
fn not_removed_unsaved() {
    refused(
        FolderError::NotRemovedUnsaved { path: path("/w/fix"), refused: vec![path("big.bin")], cap: Some(10) },
        "repeat once the folder's work is saved",
    );
}

#[test]
fn not_joined() {
    refused(
        FolderError::NotJoined {
            path: path("/w/fix"),
            branch: "refs/heads/req/core/fix-1".to_string(),
            zone_branch: "refs/heads/zone/core".to_string(),
        },
        "repeat once the request has joined its zone",
    );
}

#[test]
fn not_on_parent() {
    refused(
        FolderError::NotOnParent {
            path: path("/w/fix"),
            branch: "refs/heads/feature/x".to_string(),
            parent: "refs/heads/topic/a".to_string(),
        },
        "repeat once the checkout has joined its parent",
    );
}

#[test]
fn zone_folder() {
    refused(
        FolderError::ZoneFolder { path: path("/w/z"), zone: "core".to_string() },
        "leave the zone folder in place; ccwuji folder remove <path> --actor <name> takes request folders only",
    );
}

#[test]
fn ref_moved() {
    refused(
        FolderError::RefMoved { refname: "refs/heads/try/core/fix-1/1".to_string(), at: Some(oid('c')) },
        "repeat the same command",
    );
}

#[test]
fn attempt_refs_left() {
    refused(
        FolderError::AttemptRefsLeft {
            moved: "refs/heads/try/core/fix-1/1".to_string(),
            at: None,
            removed: Vec::new(),
        },
        "repeat the same command",
    );
}

#[test]
fn removed_refs_left() {
    refused(
        FolderError::RemovedRefsLeft {
            path: path("/w/fix"),
            branch: "refs/heads/req/core/fix-1".to_string(),
            moved: "refs/wuji/snap/core/fix-1".to_string(),
            at: Some(oid('d')),
        },
        "nothing to do now: the branch and its snapshot ref are left with their work",
    );
}

#[test]
fn extra_ref_refused() {
    refused(
        FolderError::ExtraRefRefused { refname: "refs/heads/main".to_string(), reason: "is protected".to_string() },
        "repeat without that ref",
    );
}

#[test]
fn folder_unreachable_names_the_volume_and_the_hand_unlock_of_its_path() {
    let rows = [("/v/fix", "/v/fix"), ("/v/my fix", "'/v/my fix'")];
    for (folder, word) in rows {
        let error = FolderError::FolderUnreachable { path: path(folder), why: "/v is on volume 9".to_string() };
        let printed = folder_refusal(&error, false)
            .map(|(exit, next)| (exit, fill_next_words(&next, |word| shell_word_for(word, false))));
        let next = format!(
            "reach the volume it was on, then repeat; if it was deleted from a volume that came back under another \
             identity, unlock and prune it by hand (git worktree unlock {word}, git worktree prune) and the next \
             ccwuji sweep --actor <name> deletes its joined branch"
        );
        assert_eq!(printed, Some((ExitCode::Refused, next)), "{folder}");
    }
}

#[test]
fn step_refused_is_a_failure() {
    let partly_removed = FolderError::PartlyRemoved { path: path("/wt/a"), left: vec![path(".git"), path("build")] };
    for own in [true, false] {
        assert_eq!(
            folder_refusal(&partly_removed, own),
            Some((ExitCode::Failure, "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep".to_string())),
            "own {own}"
        );
    }
    let error = FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() };
    assert_eq!(
        folder_refusal(&error, false),
        Some((
            ExitCode::Failure,
            "move what the step names out of the way, then repeat the same command".to_string()
        ))
    );
}
