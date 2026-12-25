use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED};
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use land::publish_with_push_judged_recorded;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::{FileSystem, GitFolder, LogOps};
use wuji_types::{GitError, PublishAnswer, PublishError, PublishRecordedError};

fn publish(push: bool, attached: bool) {
    let (fx, squash) = Fixture::landed();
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
    let landing = fx.landing_json();
    let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, push, false, Some(&REQUIRE_NONE));
    if attached {
        assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![path]));
        assert_eq!(fx.remote_main(), Some(fx.base.clone()));
        assert_eq!(fx.branch("main"), fx.base);
        assert_eq!(fx.landing_json(), landing);
        assert!(log.read_op_log().unwrap().records.is_empty());
    } else {
        let result = require_publish_done(answer.unwrap());
        assert_eq!(result.answer, PublishAnswer::Published { origin: squash.commit.clone() });
        assert_eq!(result.pushed, push);
        assert_eq!(fx.branch("main"), squash.commit);
        assert_eq!(fx.branch("integration"), squash.commit);
        assert_eq!(git.head(&top).unwrap().1, Some(squash.commit.clone()));
        assert_eq!(fx.remote_main(), Some(if push { squash.commit.clone() } else { fx.base.clone() }));
        assert_eq!(fx.landing_json(), None);
    }
}

macro_rules! cases {
    ($($name:ident: $push:expr, $attached:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { publish($push, $attached); }
    )+};
}
cases!(checked_out_push_attached: true, true; checked_out_push_detached: true, false;
    checked_out_no_push_attached: false, true; checked_out_no_push_detached: false, false);

#[test]
fn checked_out_nothing_to_publish() {
    let fx = Fixture::new();
    let files = Arc::new(Memory::new());
    let top = PathBuf::from(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    files.create_dir_all(&top).unwrap();
    let git = fx.git.clone().with_files(files);
    git.put_on_branch(&top, "refs/heads/integration", None).unwrap();
    let path = top.join("linked");
    git.worktree_add(&path, &fx.base, None).unwrap();
    git.put_on_branch(&path, "refs/heads/main", None).unwrap();
    let log = LogMemory::new(&git);
    let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    assert_eq!(require_publish_done(answer.unwrap()).answer, PublishAnswer::NothingToPublish);
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
}

#[test]
fn checked_out_publish_repeat() {
    let (fx, squash) = Fixture::landed();
    fx.set_ref("refs/heads/main", &squash.commit);
    fx.push_remote_main(&squash.commit);
    let files = Arc::new(Memory::new());
    let top = PathBuf::from(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    files.create_dir_all(&top).unwrap();
    let git = fx.git.clone().with_files(files);
    git.put_on_branch(&top, "refs/heads/integration", None).unwrap();
    let path = top.join("linked");
    git.worktree_add(&path, &squash.commit, None).unwrap();
    git.put_on_branch(&path, "refs/heads/main", None).unwrap();
    let log = LogMemory::new(&git);
    let before = log.read_op_log().unwrap().records;
    let landing = fx.landing_json();
    let answer = publish_with_push_judged_recorded(&git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![path]));
    assert_eq!(log.read_op_log().unwrap().records, before);
    assert_eq!(fx.landing_json(), landing);
}

#[test]
fn checked_out_worktree_list_fails() {
    let (fx, _) = Fixture::landed();
    let log = LogMemory::new(&fx.git);
    let error = GitError { args: vec!["worktree".into(), "list".into()], code: Some(1), stderr: "worktree list failed".into() };
    fx.git.fail_once("worktree_list", error.clone());
    let answer = publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Git(found))) if found == error));
    assert_eq!(fx.remote_main(), Some(fx.base.clone()));
    assert_eq!(fx.branch("main"), fx.base);
    assert!(log.read_op_log().unwrap().records.is_empty());
}
