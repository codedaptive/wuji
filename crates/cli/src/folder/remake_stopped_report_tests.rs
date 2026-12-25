// codechi:test zut
use std::path::PathBuf;

use folders::{FolderError, RemakeStopped};
use wuji_types::LockError;

use super::remake_stopped_report;
use crate::report::{ExitCode, Report};

#[test]
fn remake_stopped_report_puts_the_remade_folders_before_the_lock_fault_or_the_verbs_refusal() {
    let remade = || vec![PathBuf::from("/work/tries/try-1")];
    let disk = || FolderError::DiskProbe { path: PathBuf::from("/work"), reason: "gone".into() };
    let rows = [
        (
            "keep",
            RemakeStopped { remade: remade(), error: FolderError::Lock(LockError::BadName("x/y".into())) },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec![
                    "re-made the orphan attempt folder /work/tries/try-1".into(),
                    "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing set aside".into(),
                ],
                owner: None,
                next: "report this line".into(),
                fields: vec![],
            },
        ),
        (
            "keep",
            RemakeStopped { remade: remade(), error: disk() },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec![
                    "re-made the orphan attempt folder /work/tries/try-1".into(),
                    "ccwuji folder keep: the free disk at /work could not be read: gone".into(),
                ],
                owner: None,
                next: "repeat the same command".into(),
                fields: vec![],
            },
        ),
        (
            "drop",
            RemakeStopped { remade: vec![], error: disk() },
            Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec!["ccwuji folder drop: the free disk at /work could not be read: gone".into()],
                owner: None,
                next: "repeat the same command".into(),
                fields: vec![],
            },
        ),
    ];
    for (sub, stopped, expected) in rows {
        assert_eq!(remake_stopped_report(sub, stopped), expected, "{sub}");
    }
}
