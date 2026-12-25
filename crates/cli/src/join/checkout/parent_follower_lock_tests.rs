// codechi:test zut
use std::path::Path;

use verbs::report::ExitCode;
use wuji_types::LockName;

use super::parent_follower_lock;

#[test]
fn a_checkout_on_the_parent_is_locked_by_its_worktree_name_or_refused_by_it() {
    let lock = |git_dir: &str| parent_follower_lock(Path::new("/w/p"), Path::new(git_dir));
    assert_eq!(lock("/r/.git/worktrees/p1"), Ok(LockName::Folder("p1".to_string())));
    let refused = lock("/r/.git/worktrees/é").unwrap_err();
    assert_eq!((refused.exit, refused.outcome.as_str()), (ExitCode::Refused, "refused"));
    assert_eq!(
        refused.lines,
        ["checkout /w/p cannot be locked: its worktree name \"é\" cannot name a lock file; nothing was joined"]
    );
}
