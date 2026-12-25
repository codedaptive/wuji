use crate::fixture::{protected, refs, Fixture, ACTOR};
use land::promote;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, GitRemote, LogOps};
use wuji_types::{PromoteError, Promoted, PushLease, PushOutcome, PushRef};

fn moving_promote(attached: bool) {
    let fx = Fixture::new();
    let files = Arc::new(Memory::new());
    let top = PathBuf::from("/repo");
    files.create_dir_all(&top).unwrap();
    let git = fx.git.clone().with_files(files);
    let path = top.join("linked");
    git.worktree_add(&path, &fx.c1, Some("candidate")).unwrap();
    let push = PushRef { refname: "refs/heads/candidate".into(), new: Some(fx.c1.clone()), lease: PushLease::Absent };
    assert_eq!(git.push_labelled("origin", &[push], None, false).unwrap(), vec![PushOutcome::Pushed]);
    if !attached {
        git.worktree_remove(&path, true).unwrap();
        git.worktree_add(&path, &fx.c1, None).unwrap();
    }
    let log = LogMemory::new(&git);
    let answer = promote(&git, &log, &refs(), &protected(), "candidate", fx.c2.as_str(), ACTOR);
    if attached {
        assert!(matches!(answer, Err(PromoteError::CheckedOut { branch, paths }) if branch == "candidate" && paths == vec![path]));
        assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c1.clone()), Some(fx.c1.clone())));
        assert!(log.read_op_log().unwrap().records.is_empty());
    } else {
        assert_eq!(answer.unwrap(), Promoted::Moved { from: Some(fx.c1.clone()), to: fx.c2.clone(), pushed: true });
        assert_eq!((fx.local(), fx.remote_tip()), (Some(fx.c2.clone()), Some(fx.c2)));
    }
}

#[test]
fn checked_out_promote_attached() { moving_promote(true); }
#[test]
fn checked_out_promote_detached() { moving_promote(false); }
