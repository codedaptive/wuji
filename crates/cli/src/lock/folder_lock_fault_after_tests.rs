// codechi:test zut

use folders::FolderError;
use wuji_types::{LockError, LockRecord, OplogError};

use super::folder_lock_fault_after;
use crate::report::{ExitCode, Report};

#[test]
fn only_bad_folder_lock_names_require_reporting_after_changes() {
    let fault = Report {
        verb: "restore".into(),
        exit: ExitCode::Failure,
        outcome: "failed".into(),
        lines: vec!["the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, \
                     so this is a Wuji fault; nothing ran".into()],
        owner: None,
        next: "report this line".into(),
        fields: vec![],
    };
    let rows = [
        (FolderError::Lock(LockError::BadName("x/y".into())), Some(fault.clone())),
        (FolderError::Oplog(OplogError::Lock(LockError::BadName("x/y".into()))), Some(fault)),
        (
            FolderError::Lock(LockError::Held {
                path: "/r/.git/wuji/locks/folder-a.lock".into(),
                holder: LockRecord { start: None, pid: 42, host: "build".into(), key: "join-a".into(), since: 100 },
                removed_guards: vec![],
            }),
            None,
        ),
        (FolderError::RemovedMeanwhile { folder: "/r/a".into() }, None),
    ];
    for (error, expected) in rows {
        assert_eq!(folder_lock_fault_after("restore", &error), expected, "{error:?}");
    }
}
