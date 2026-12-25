// codechi:test zit
use crate::fixture::{commit, push_plan, remote_id, send, set, work_and_remote, ACTOR, REMOTE};
use land::push_branch;
use oplog_memory::LogMemory;
use wuji_api::{GitRemote, LogOps};
use wuji_types::{BranchPush, OpPhase, OpResult, RefMove};

const FEATURE: &str = "refs/heads/feature";

#[test]
fn push_first_publication_and_fast_forward_outside_req() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, FEATURE, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, push_plan(FEATURE, &c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    let c2 = commit(&work, "second\n", Some(&c1));
    set(&work, FEATURE, &c2);
    assert_eq!(push_branch(&work, &log, REMOTE, push_plan(FEATURE, &c2), ACTOR),
        BranchPush::Pushed { id: c2.clone(), kept: None });
    assert_eq!(remote_id(&work, REMOTE, FEATURE), Some(c2.clone()));
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "push").collect();
    assert_eq!(ours.len(), 4);
    for (pair, old, new) in [(&ours[0..2], None, c1.clone()), (&ours[2..4], Some(c1), c2)] {
        assert_eq!(pair[0].record.phase, OpPhase::Intent);
        assert_eq!(pair[1].record.phase, OpPhase::Done);
        assert_eq!(pair[0].record.op_id, pair[1].record.op_id);
        assert_eq!(pair[0].record.key, format!("push:refs/heads/feature:{}", pair[0].record.op_id));
        assert_eq!(pair[0].record.reason, "push puts refs/heads/feature on the remote");
        assert_eq!(pair[1].record.result, Some(OpResult::Moved));
        assert_eq!(pair[0].remote.as_deref(), Some(REMOTE));
        assert_eq!(pair[1].remote.as_deref(), Some(REMOTE));
        assert_eq!(pair[0].record.moves, vec![RefMove { refname: FEATURE.into(), old, new }]);
    }
    assert!(records.iter().all(|r| r.record.kind != "save-push"));
}

#[test]
fn push_rewritten_branch_is_diverged_and_the_remote_keeps_it() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, FEATURE, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, push_plan(FEATURE, &c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    let r2 = commit(&work, "rewritten root\n", None);
    set(&work, FEATURE, &r2);
    let before = log.read_marked_log().unwrap().records;
    assert_eq!(push_branch(&work, &log, REMOTE, push_plan(FEATURE, &r2), ACTOR),
        BranchPush::Diverged { remote_id: Some(c1.clone()), missing_here: false });
    assert_eq!(remote_id(&work, REMOTE, FEATURE), Some(c1));
    assert!(work.ls_remote(REMOTE, &[]).unwrap().iter().all(|(_, name)| !name.starts_with("refs/wuji/")));
    assert_eq!(log.read_marked_log().unwrap().records, before);
}

#[test]
fn push_remote_past_tip_is_remote_ahead() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    let c2 = commit(&work, "second\n", Some(&c1));
    set(&work, FEATURE, &c1);
    send(&work, REMOTE, FEATURE, &c2);
    let before = log.read_marked_log().unwrap().records;
    assert_eq!(push_branch(&work, &log, REMOTE, push_plan(FEATURE, &c1), ACTOR),
        BranchPush::RemoteAhead { remote_id: c2.clone() });
    assert_eq!(remote_id(&work, REMOTE, FEATURE), Some(c2));
    assert_eq!(log.read_marked_log().unwrap().records, before);
}
