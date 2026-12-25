use crate::fixture::{hotfix_rule, record, refs, rule, Fixture, ACTOR, NOT_GUARDED};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, LogOps};
use wuji_types::{CheckedPublish, HotfixJudged, HotfixOutcome, PublishError, PublishRecordedError};

fn hotfix(attached: bool) {
    let fx = Fixture::new();
    let files = Arc::new(Memory::new());
    let top = PathBuf::from(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    files.create_dir_all(&top).unwrap();
    let git = fx.git.clone().with_files(files);
    git.put_on_branch(&top, "refs/heads/integration", None).unwrap();
    let path = top.join("linked");
    git.worktree_add(&path, &fx.base, None).unwrap();
    git.put_on_branch(&path, "refs/heads/main", None).unwrap();
    if !attached {
        git.worktree_remove(&path, true).unwrap();
        git.worktree_add(&path, &fx.base, None).unwrap();
    }
    let log = LogMemory::new(&git);
    let h = fx.hotfix();
    record(&git, &log, "hotfix-proof", &h);
    let before = log.read_op_log().unwrap().records;
    let answer = publish_hotfix_recorded(&git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&rule()), Some(&hotfix_rule()), &h);
    if attached {
        assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![path]));
        assert_eq!(fx.remote_main(), fx.base);
        assert_eq!(fx.branch("main"), fx.base);
        assert_eq!(fx.branch("integration"), fx.base);
        assert_eq!(log.read_op_log().unwrap().records, before);
    } else {
        assert_eq!(answer.unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
        assert_eq!(fx.remote_main(), h);
        assert_eq!(fx.branch("main"), h);
        assert_eq!(fx.branch("integration"), h);
        assert_eq!(git.head(&top).unwrap().1, Some(h));
    }
}

#[test]
fn checked_out_hotfix_attached() { hotfix(true); }
#[test]
fn checked_out_hotfix_detached() { hotfix(false); }

#[test]
fn checked_out_hotfix_repeat() {
    let fx = Fixture::new();
    let h = fx.hotfix();
    fx.set_ref("refs/heads/main", &h);
    fx.set_ref("refs/heads/integration", &h);
    fx.push_remote_main(&h);
    let files = Arc::new(Memory::new());
    let top = PathBuf::from(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    files.create_dir_all(&top).unwrap();
    let git = fx.git.clone().with_files(files);
    git.put_on_branch(&top, "refs/heads/integration", None).unwrap();
    let path = top.join("linked");
    git.worktree_add(&path, &h, None).unwrap();
    git.put_on_branch(&path, "refs/heads/main", None).unwrap();
    let log = LogMemory::new(&git);
    record(&git, &log, "hotfix-proof", &h);
    let before = log.read_op_log().unwrap().records;
    let answer = publish_hotfix_recorded(&git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&rule()), Some(&hotfix_rule()), &h);
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![path]));
    assert_eq!(log.read_op_log().unwrap().records, before);
}
