// codechi:test rit

use std::path::{Path, PathBuf};

use wuji_types::{GitError, Oid, SnapshotError, WujiTrailerError};

use super::saved_state_report;
use verbs::report::{ExitCode, OutValue, Report};

fn failed(verb: &str, what: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![what.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

fn assert_absent(report: &Report, marker: &str) {
    assert!(report.lines.iter().all(|line| !line.contains(marker)), "{marker:?} shows in {:?}", report.lines);
}

#[test]
fn git_is_the_clis_tree_line_under_the_verb_without_gitios_text() {
    let error = SnapshotError::Git(GitError {
        args: vec!["write-tree".to_string()],
        code: Some(128),
        stderr: "fatal: GITMARKER-tree-broke\n".to_string(),
    });
    let report = saved_state_report(&error, "r1", "z1", "status", None, None);
    assert_eq!(report, failed("status", "git failed while building the folder's tree"));
    assert_absent(&report, "GITMARKER");
    assert_absent(&report, "write-tree");
}

#[test]
fn nested_git_errors_distinguish_the_missing_folder_and_report_prior_moves() {
    let own = Path::new("/w/cli");
    let other = Path::new("/w/other");
    let trailers = |path| SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(path)));
    let index = |path| SnapshotError::IndexNotSet {
        commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(),
        error: GitError::no_folder(path),
    };
    let gone = |lines| Report {
        verb: "status".to_string(),
        exit: ExitCode::Refused,
        outcome: "folder-gone".to_string(),
        lines,
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
    };
    let rows = [
        ("own trailers", trailers(own), gone(vec!["no folder at /w/cli; nothing changed".to_string()])),
        ("other trailers", trailers(other), failed("status", "git trailers failed: git: no exit code: no folder at /w/other")),
        ("own index", index(own), gone(vec![
            "the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved".to_string(),
            "no folder at /w/cli; nothing else changed".to_string(),
        ])),
        ("other index", index(other), Report {
            lines: vec![
                "the folder's index could not be set to commit 0123456789abcdef0123456789abcdef01234567's tree: \
                 git: no exit code: no folder at /w/other".to_string(),
                "the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved".to_string(),
                "the index step left the files untouched; the index is the old one, or the saved tree without its \
                 skip-worktree bits if the sparse-checkout reapply failed; a repeat sets it".to_string(),
            ],
            ..failed("status", "")
        }),
    ];
    for (case, error, expected) in rows {
        assert_eq!(saved_state_report(&error, "r1", "z1", "status", None, Some(own)), expected, "{case}");
    }
}

#[test]
fn file_size_names_the_path_without_the_io_errors_text() {
    let error = SnapshotError::FileSize {
        path: PathBuf::from("src/loop.rs"),
        error: std::io::Error::other("IOMARKER too many links"),
    };
    let report = saved_state_report(&error, "r1", "z1", "disk", None, None);
    assert_eq!(report, failed("disk", "the size of src/loop.rs could not be read"));
    assert_absent(&report, "IOMARKER");
}

#[test]
fn bad_target_names_request_and_zone_without_its_reason() {
    let error = SnapshotError::BadTarget { reason: "REASONMARKER attempt 0 is not 1 or more".to_string() };
    let report = saved_state_report(&error, "fix-parser", "core", "status", None, None);
    assert_eq!(report, failed("status", "the snapshot ref of request fix-parser in zone core cannot be named"));
    assert_absent(&report, "REASONMARKER");
}

#[test]
fn unborn_head_is_the_head_refusal_whose_next_is_a_repeat_under_the_given_verb() {
    let error = SnapshotError::UnbornHead { folder: PathBuf::from("/work/req") };
    let report = saved_state_report(&error, "r1", "z1", "disk", None, None);
    assert_eq!(
        report,
        Report {
            verb: "disk".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["HEAD of the folder /work/req has no commit".to_string()],
            owner: Some("the folder's HEAD".to_string()),
            next: "check out the request's branch in the folder, then repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn unborn_head_in_an_attempt_folder_names_the_try_branch_as_its_next() {
    let error = SnapshotError::UnbornHead { folder: PathBuf::from("/work/try-1") };
    let report = saved_state_report(&error, "task", "core", "status", Some("try/core/task/1"), None);
    assert_eq!(
        report,
        Report {
            verb: "status".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["HEAD of the folder /work/try-1 has no commit".to_string()],
            owner: Some("the folder's HEAD".to_string()),
            next: "check out the branch try/core/task/1 in the attempt's folder, then repeat the same command"
                .to_string(),
            fields: Vec::new(),
        }
    );
}
