// codechi:test zut
use std::path::PathBuf;

use verbs::report::{ExitCode, Report};
use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, ListedRecord, Oid};

use super::{not_removed_report, removal_refused_report};

#[test]
fn a_checkout_refused_removal_is_told_of_its_parent_and_never_of_a_request() {
    let base = Oid::parse(&"e".repeat(40)).expect("a valid oid");
    let checkout = ListedRecord::Checkout(CheckoutRecord {
        branch: "refs/heads/fix-a".to_string(),
        parent: "refs/heads/topic".to_string(),
        base: base.clone(),
        paths: vec!["src".to_string()],
        actor: "ann".to_string(),
    });
    let request = ListedRecord::Folder(FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("task".to_string()),
        base,
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: None,
    });
    let path = || PathBuf::from("/w/a");
    let not_joined = FolderError::NotJoined {
        path: path(),
        branch: "refs/heads/fix-a".to_string(),
        zone_branch: "refs/heads/topic".to_string(),
    };
    let not_on_parent = FolderError::NotOnParent {
        path: PathBuf::from("/w/fix"),
        branch: "refs/heads/feature/x".to_string(),
        parent: "refs/heads/topic/a".to_string(),
    };
    let not_a_folder = FolderError::NotAFolder { path: path(), reason: "its HEAD is on refs/heads/x".to_string() };
    for (error, outcome, line, next) in [
        (
            &not_joined,
            "refused",
            "branch refs/heads/fix-a of /w/a is not contained in refs/heads/topic",
            "repeat once the checkout has joined its parent",
        ),
        (
            &not_on_parent,
            "refused",
            "branch feature/x of /w/fix is not contained in topic/a, and its changes are not on it",
            "repeat once the checkout has joined its parent",
        ),
        (
            &not_a_folder,
            "refused",
            "/w/a is not a Wuji folder: its HEAD is on refs/heads/x",
            "put its HEAD back on fix-a, then repeat",
        ),
    ] {
        assert_eq!(
            removal_refused_report(&checkout, error),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: outcome.to_string(),
                lines: vec![line.to_string()],
                owner: Some("this checkout".to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            }
        );
        assert_eq!(removal_refused_report(&request, error), not_removed_report("remove", error));
    }
    let partly_removed = FolderError::PartlyRemoved {
        path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")],
    };
    for record in [&checkout, &request] {
        assert_eq!(removal_refused_report(record, &partly_removed), Report {
            verb: "folder".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "/wt/a was partly removed: git removed its worktree entry and left .git, build".to_string(),
                "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there".to_string(),
            ],
            owner: Some("whoever holds files in /wt/a open, or may delete them".to_string()),
            next: "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep".to_string(),
            fields: Vec::new(),
        }, "{record:?}");
    }
    let parent_gone = FolderError::ParentMissing { parent: "refs/heads/topic".to_string() };
    let report = removal_refused_report(&checkout, &parent_gone);
    assert_eq!(report.lines, ["topic does not exist"]);
    assert_eq!(report.exit, ExitCode::Refused);
}
