// codechi:test zut

use std::path::PathBuf;

use folders::FolderError;
use wuji_types::{LockError, LockRecord, OplogError};

use super::set_aside_lock_fault;
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn busy_folder_locks_and_bad_names_report_nothing_set_aside() {
    let rows = [
        (
            FolderError::Lock(LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/folder-a.lock"),
                holder: LockRecord { start: None, pid: 4242, host: "build-7".into(), key: "join-a1b2".into(), since: 1_763_100_000 },
                removed_guards: Vec::new(),
            }),
            Some(Report {
                verb: "folder".into(),
                exit: ExitCode::Busy,
                outcome: "busy".into(),
                lines: vec!["the lock /r/.git/wuji/locks/folder-a.lock is held by pid 4242 on build-7 for op join-a1b2 \
                             since 1763100000 (unix seconds); nothing set aside"
                    .into()],
                owner: Some("pid 4242 on build-7".into()),
                next: "repeat the same command later".into(),
                fields: vec![
                    ("holder_pid".into(), OutValue::Number(4242)),
                    ("holder_host".into(), OutValue::Text("build-7".into())),
                    ("holder_key".into(), OutValue::Text("join-a1b2".into())),
                    ("since".into(), OutValue::Number(1_763_100_000)),
                ],
            }),
        ),
        (
            FolderError::Lock(LockError::Contended {
                path: PathBuf::from("/r/.git/wuji/locks/folder-a.lock"),
                removed_guards: Vec::new(),
            }),
            Some(Report {
                verb: "folder".into(),
                exit: ExitCode::Busy,
                outcome: "busy".into(),
                lines: vec!["the lock /r/.git/wuji/locks/folder-a.lock kept changing hands; nothing set aside".into()],
                owner: None,
                next: "repeat the same command later".into(),
                fields: Vec::new(),
            }),
        ),
        (
            FolderError::Lock(LockError::BadName("x/y".into())),
            Some(Report {
                verb: "folder".into(),
                exit: ExitCode::Failure,
                outcome: "failed".into(),
                lines: vec!["the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, \
                             so this is a Wuji fault; nothing set aside"
                    .into()],
                owner: None,
                next: "report this line".into(),
                fields: Vec::new(),
            }),
        ),
        (
            FolderError::Oplog(OplogError::Lock(LockError::Held {
                path: PathBuf::from("/r/.git/wuji/locks/folder-a.lock"),
                holder: LockRecord { start: None, pid: 4242, host: "build-7".into(), key: "join-a1b2".into(), since: 1_763_100_000 },
                removed_guards: Vec::new(),
            })),
            Some(Report {
                verb: "folder".into(), exit: ExitCode::Busy, outcome: "busy".into(),
                lines: vec!["the lock /r/.git/wuji/locks/folder-a.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 (unix seconds); nothing set aside".into()],
                owner: Some("pid 4242 on build-7".into()), next: "repeat the same command later".into(),
                fields: vec![("holder_pid".into(), OutValue::Number(4242)), ("holder_host".into(), OutValue::Text("build-7".into())), ("holder_key".into(), OutValue::Text("join-a1b2".into())), ("since".into(), OutValue::Number(1_763_100_000))],
            }),
        ),
        (FolderError::Lock(LockError::HostUnknown("no hostname".into())), None),
    ];
    for (error, expected) in rows {
        assert_eq!(set_aside_lock_fault(&error), expected, "{error:?}");
    }
}
