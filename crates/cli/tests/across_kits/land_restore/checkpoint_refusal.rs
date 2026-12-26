// codechi:test rit
use super::support::{commit, git_oid, git_out};
use crate::support::{with_land_log, write_hook};
use gitio::Git;
use land::push_branch;
use wuji_api::LogOps;
use testkit::TestRepo;
use wuji_api::{GitRemote, GitRepo};
use wuji_types::{BranchPush, OpPhase, OpResult, PushPlan};

const ACTOR: &str = "zit@checkpoint";
const REFNAME: &str = "refs/heads/req/land/r1";

#[test]
fn pre_receive_refusal_closes_the_intent_failed() {
    let repo = TestRepo::new().unwrap();
    let at = repo.path.as_path();
    let git = Git::new(at);
    let bare = at.join("remote.git");
    let remote = bare.to_str().unwrap();
    git_out(at, &["init", "-q", "--bare", remote], None);
    let tip = commit(at, &git_oid(at, &["mktree"], Some(b"")), &[], "first\n");
    git_out(at, &["update-ref", REFNAME, tip.as_str()], None);
    let common = git.common_dir().unwrap();
    crate::support::with_op_log(&git, &common, |log| log.recover()).unwrap();
    write_hook(&bare, "pre-receive", b"#!/bin/sh\nexit 1\n");
    let plan = PushPlan {
        kind: "save-push".to_string(),
        refname: REFNAME.to_string(),
        tip: tip.clone(),
        kept: Some("refs/wuji/checkpoints/land/r1/".to_string()),
    };

    assert_eq!(
        with_land_log(&git, |log| push_branch(&git, log, remote, plan, ACTOR)),
        BranchPush::RemoteRefused { why: "a hook on the remote refused it".into() }
    );

    assert_eq!(git.ls_remote(remote, &[REFNAME.into()]).unwrap(), vec![]);
    let log = crate::support::with_store(&common, oplog::read_marked_log_in).unwrap().records;
    let ours: Vec<_> = log.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 2);
    assert_eq!(ours[0].record.phase, OpPhase::Intent);
    assert_eq!(ours[1].record.op_id, ours[0].record.op_id);
    assert_eq!(ours[1].record.phase, OpPhase::Failed);
    assert_eq!(ours[1].record.result, Some(OpResult::NotMoved { refs: vec![(REFNAME.into(), None)] }));
    assert_eq!(ours[1].remote.as_deref(), Some(remote));
}
