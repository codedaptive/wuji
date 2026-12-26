// codechi:test zut
use verbs::report::{ExitCode, Report};
use wuji_types::LockName;

use super::push_lock;

#[test]
fn push_locks_a_branch_or_refuses_an_invalid_lock_name() {
    for (branch, expected) in [
        ("main", Ok(LockName::Join("main".into()))),
        ("work-2_a.b", Ok(LockName::Join("work-2_a.b".into()))),
        ("topic/a", Err("the branch name \"topic/a\" cannot name a lock file; nothing ran")),
        (".hidden", Err("the branch name \".hidden\" cannot name a lock file; nothing ran")),
    ] {
        let expected = expected.map_err(|line| Report {
            verb: "push".into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines: vec![line.into()],
            owner: None,
            next: "push a branch named with letters, digits, '-', '_' and '.', not starting with '.'".into(),
            fields: vec![],
        });
        assert_eq!(push_lock(branch), expected, "{branch}");
    }
}
