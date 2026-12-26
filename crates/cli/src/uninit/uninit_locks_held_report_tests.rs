// codechi:test zut
use wuji_types::{LockError, LockRecord};

use super::{uninit_locks_held_report, UninitRemoval};
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn uninit_locks_held_report_cases() {
    let removal = UninitRemoval {
        hooks: vec![], folders: vec![], branches: vec!["zone".into()], refs: vec![],
        guard_line: None, set_aside_left: vec![], worktree_config: false, remote: Some("origin".into()),
    };
    for (error, line, owner, fields) in [
        (
            LockError::Held {
                path: "locks/folder-a".into(),
                holder: LockRecord { pid: 42, host: "host".into(), key: "save".into(), since: 7, start: None },
                removed_guards: vec![],
            },
            "the lock locks/folder-a is held by pid 42 on host for op save since 7 (unix seconds)",
            Some("pid 42 on host".into()),
            vec![
                ("holder_pid".into(), OutValue::Number(42)),
                ("holder_host".into(), OutValue::Text("host".into())),
                ("holder_key".into(), OutValue::Text("save".into())),
                ("since".into(), OutValue::Number(7)),
            ],
        ),
        (
            LockError::Contended { path: "locks/b".into(), removed_guards: vec![] },
            "the lock locks/b kept changing hands", None, vec![],
        ),
    ] {
        assert_eq!(uninit_locks_held_report(&removal, &error), Report {
            verb: "uninit".into(), exit: ExitCode::Busy, outcome: "busy".into(),
            lines: vec![
                line.into(),
                "removed the guard's 0 hooks, 0 folders, 1 branches and 0 hidden refs; the state is kept".into(),
            ],
            owner, next: "repeat the same command later".into(), fields,
        }, "{line}");
    }
}
