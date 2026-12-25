// codechi:test zit
use crate::fixture::{commit, open_checkpoint_intent, push_plan, remote_id, save_push, send, set, work_and_remote, ACTOR, REFNAME, REMOTE};
use git_memory::GitMemory;
use land::push_branch;
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRemote, LogOps};
use wuji_types::{open_marked_intents, BranchPush, GitError, OpPhase, OpResult, OplogError, RefMove};

#[test]
fn first_push_fast_forward_and_repeat() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(c1.clone()));
    let c2 = commit(&work, "second\n", Some(&c1));
    set(&work, REFNAME, &c2);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c2), ACTOR),
        BranchPush::Pushed { id: c2.clone(), kept: None });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(c2.clone()));
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 4);
    for (pair, old, new) in [(&ours[0..2], None, c1.clone()), (&ours[2..4], Some(c1), c2.clone())] {
        assert_eq!(pair[0].record.phase, OpPhase::Intent);
        assert_eq!(pair[1].record.phase, OpPhase::Done);
        assert_eq!(pair[0].record.op_id, pair[1].record.op_id);
        assert_eq!(pair[0].record.key, format!("save-push:{REFNAME}:{}", pair[0].record.op_id));
        assert_eq!(pair[1].record.result, Some(OpResult::Moved));
        assert_eq!(pair[0].remote.as_deref(), Some(REMOTE));
        assert_eq!(pair[1].remote.as_deref(), Some(REMOTE));
        assert_eq!(pair[0].record.moves, vec![RefMove { refname: REFNAME.into(), old, new }]);
    }
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c2), ACTOR), BranchPush::AlreadyThere { id: c2 });
    assert_eq!(log.read_marked_log().unwrap().records, records);
}

#[test]
fn replay_keeps_the_previous_checkpoint_and_repeat_is_idle() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    let r2 = commit(&work, "replayed root\n", None);
    set(&work, REFNAME, &r2);
    let kept = format!("refs/wuji/checkpoints/land/r1/{}", c1.as_str());
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&r2), ACTOR),
        BranchPush::Pushed { id: r2.clone(), kept: Some(kept.clone()) });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(r2.clone()));
    assert_eq!(remote_id(&work, REMOTE, &kept), Some(c1.clone()));
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 4);
    assert_eq!(ours[2].record.phase, OpPhase::Intent);
    assert_eq!(ours[2].record.key, format!("save-push:{REFNAME}:{}", ours[2].record.op_id));
    assert_eq!(ours[2].remote.as_deref(), Some(REMOTE));
    assert_eq!(ours[2].record.moves, vec![
        RefMove { refname: REFNAME.into(), old: Some(c1.clone()), new: r2.clone() },
        RefMove { refname: kept.clone(), old: None, new: c1.clone() },
    ]);
    assert_eq!(ours[3].record.phase, OpPhase::Done);
    assert_eq!(ours[3].record.op_id, ours[2].record.op_id);
    assert_eq!(ours[3].record.result, Some(OpResult::Moved));
    assert_eq!(ours[3].remote.as_deref(), Some(REMOTE));
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&r2), ACTOR), BranchPush::AlreadyThere { id: r2 });
    assert_eq!(log.read_marked_log().unwrap().records, records);
    assert_eq!(remote_id(&work, REMOTE, &kept), Some(c1));
}

#[test]
fn another_clone_moves_the_remote_and_diverges() {
    let (work, remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    let other = GitMemory::new("/other");
    other.add_remote(REMOTE, &remote);
    let x = commit(&other, "other clone\n", None);
    set(&other, REFNAME, &x);
    send(&other, REMOTE, REFNAME, &x);
    let c2 = commit(&work, "second\n", Some(&c1));
    set(&work, REFNAME, &c2);
    let before = log.read_marked_log().unwrap().records;
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c2), ACTOR),
        BranchPush::Diverged { remote_id: Some(x.clone()), missing_here: false });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(x));
    assert!(work.ls_remote(REMOTE, &[]).unwrap().iter().all(|(_, name)| !name.starts_with("refs/wuji/checkpoints/")));
    assert_eq!(log.read_marked_log().unwrap().records, before);
}

#[test]
fn a_verified_checkpoint_missing_here_is_diverged_and_nothing_is_pushed() {
    let (work, remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let tip = commit(&work, "local tip\n", None);
    set(&work, REFNAME, &tip);
    let other = GitMemory::new("/other");
    other.add_remote(REMOTE, &remote);
    let remote_tip = commit(&other, "remote tip\n", None);
    set(&other, REFNAME, &remote_tip);
    send(&other, REMOTE, REFNAME, &remote_tip);
    assert!(work.commit_info(&remote_tip).is_err());
    let intent = open_checkpoint_intent(&log, REMOTE, vec![RefMove {
        refname: REFNAME.into(), old: None, new: remote_tip.clone(),
    }]);
    let kept = format!("refs/wuji/checkpoints/land/r1/{}", remote_tip.as_str());
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&tip), ACTOR),
        BranchPush::Diverged { remote_id: Some(remote_tip.clone()), missing_here: true });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(remote_tip));
    assert_eq!(remote_id(&work, REMOTE, &kept), None);
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 2);
    assert_eq!(ours[0].record.op_id, intent.op_id);
    assert_eq!(ours[0].record.phase, OpPhase::Intent);
    assert_eq!(ours[1].record.op_id, intent.op_id);
    assert_eq!(ours[1].record.phase, OpPhase::Done);
    assert_eq!(ours[1].record.result, Some(OpResult::Moved));
}

#[test]
fn a_close_failure_after_a_verified_push_still_answers_pushed() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    log.fail_once("close_intent", OplogError::Malformed { line: None, reason: "unwritable".into() });
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(c1.clone()));
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 1);
    assert_eq!(ours[0].record.phase, OpPhase::Intent);
    let intent_id = ours[0].record.op_id.clone();
    assert!(open_marked_intents(&records).iter().any(|r| r.record.op_id == intent_id));
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR), BranchPush::AlreadyThere { id: c1 });
    let records = log.read_marked_log().unwrap().records;
    let closes: Vec<_> = records.iter().filter(|r| r.record.op_id == intent_id && r.record.phase != OpPhase::Intent).collect();
    assert_eq!(closes.len(), 1);
    assert_eq!(closes[0].record.phase, OpPhase::Done);
    assert!(!open_marked_intents(&records).iter().any(|r| r.record.op_id == intent_id));
}

#[test]
fn an_unclosed_verified_push_is_settled_before_the_keep_decision() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    send(&work, REMOTE, REFNAME, &c1);
    let intent = open_checkpoint_intent(&log, REMOTE, vec![RefMove {
        refname: REFNAME.into(), old: None, new: c1.clone(),
    }]);
    let r2 = commit(&work, "replayed root\n", None);
    set(&work, REFNAME, &r2);
    let kept = format!("refs/wuji/checkpoints/land/r1/{}", c1.as_str());
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&r2), ACTOR),
        BranchPush::Pushed { id: r2.clone(), kept: Some(kept.clone()) });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(r2));
    assert_eq!(remote_id(&work, REMOTE, &kept), Some(c1));
    let records = log.read_marked_log().unwrap().records;
    let ours: Vec<_> = records.iter().filter(|r| r.record.kind == "save-push").collect();
    assert_eq!(ours.len(), 4);
    assert_eq!(ours[0].record.op_id, intent.op_id);
    assert_eq!(ours[0].record.phase, OpPhase::Intent);
    assert_eq!(ours[1].record.op_id, intent.op_id);
    assert_eq!(ours[1].record.phase, OpPhase::Done);
    assert_eq!(ours[1].record.result, Some(OpResult::Moved));
    assert_ne!(ours[2].record.op_id, intent.op_id);
    assert_eq!(ours[2].record.phase, OpPhase::Intent);
    assert_eq!(ours[3].record.op_id, ours[2].record.op_id);
    assert_eq!(ours[3].record.phase, OpPhase::Done);
}

#[test]
fn unreachable_remote_can_be_retried_with_the_same_commit() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let tip = commit(&work, "first\n", None);
    set(&work, REFNAME, &tip);
    work.fail_once("ls_remote", GitError { args: vec!["ls-remote".into()], code: Some(128),
        stderr: "Could not read from remote repository\n".into() });
    match push_branch(&work, &log, REMOTE, save_push(&tip), ACTOR) {
        BranchPush::Unreachable { reason } => assert!(reason.contains("Could not read from remote repository")),
        other => panic!("expected Unreachable, got {other:?}"),
    }
    assert_eq!(remote_id(&work, REMOTE, REFNAME), None);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&tip), ACTOR),
        BranchPush::Pushed { id: tip.clone(), kept: None });
    assert_eq!(remote_id(&work, REMOTE, REFNAME), Some(tip));
}

#[test]
fn open_intents_are_settled_before_an_already_there_answer() {
    let (work, _remote) = work_and_remote();
    let log = LogMemory::new(&work);
    let c1 = commit(&work, "first\n", None);
    set(&work, REFNAME, &c1);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR),
        BranchPush::Pushed { id: c1.clone(), kept: None });
    let c9 = commit(&work, "unreached\n", Some(&c1));
    let done = open_checkpoint_intent(&log, REMOTE, vec![RefMove { refname: REFNAME.into(), old: None, new: c1.clone() }]);
    let failed = open_checkpoint_intent(&log, REMOTE, vec![RefMove { refname: REFNAME.into(), old: None, new: c9 }]);
    assert_eq!(push_branch(&work, &log, REMOTE, save_push(&c1), ACTOR), BranchPush::AlreadyThere { id: c1.clone() });
    let records = log.read_marked_log().unwrap().records;
    let closes: Vec<_> = records.iter().filter(|r| r.record.op_id == done.op_id && r.record.phase != OpPhase::Intent).collect();
    assert_eq!(closes.len(), 1);
    assert_eq!(closes[0].record.phase, OpPhase::Done);
    assert_eq!(closes[0].record.result, Some(OpResult::Moved));
    let closes: Vec<_> = records.iter().filter(|r| r.record.op_id == failed.op_id && r.record.phase != OpPhase::Intent).collect();
    assert_eq!(closes.len(), 1);
    assert_eq!(closes[0].record.phase, OpPhase::Failed);
    assert_eq!(closes[0].record.result, Some(OpResult::NotMoved { refs: vec![(REFNAME.into(), Some(c1))] }));
    assert!(!open_marked_intents(&records).iter().any(|r| r.record.kind == "save-push"));
}

#[test]
fn an_open_rewrite_intent_settles_from_both_refs() {
    for (row, kept_landed) in [("both landed", true), ("kept absent", false)] {
        let (work, _remote) = work_and_remote();
        let log = LogMemory::new(&work);
        let c1 = commit(&work, "first\n", None);
        let r2 = commit(&work, "replayed root\n", None);
        let kept = format!("refs/wuji/checkpoints/land/r1/{}", c1.as_str());
        set(&work, REFNAME, &r2);
        send(&work, REMOTE, REFNAME, &r2);
        if kept_landed {
            send(&work, REMOTE, &kept, &c1);
        }
        let intent = open_checkpoint_intent(&log, REMOTE, vec![
            RefMove { refname: REFNAME.into(), old: Some(c1.clone()), new: r2.clone() },
            RefMove { refname: kept.clone(), old: None, new: c1 },
        ]);
        assert_eq!(push_branch(&work, &log, REMOTE, save_push(&r2), ACTOR), BranchPush::AlreadyThere { id: r2 }, "{row}");
        let records = log.read_marked_log().unwrap().records;
        let closes: Vec<_> = records.iter().filter(|r| r.record.op_id == intent.op_id && r.record.phase != OpPhase::Intent).collect();
        assert_eq!(closes.len(), 1, "{row}");
        let (phase, result) = if kept_landed { (OpPhase::Done, OpResult::Moved) }
            else { (OpPhase::Failed, OpResult::NotMoved { refs: vec![(kept, None)] }) };
        assert_eq!(closes[0].record.phase, phase, "{row}");
        assert_eq!(closes[0].record.result, Some(result), "{row}");
    }
}

#[test]
fn a_name_outside_refs_heads_is_refused_with_nothing_read_or_pushed() {
    for refname in ["refs/tags/v1", "refs/wuji/snap/land", "main"] {
        let (work, _remote) = work_and_remote();
        let log = LogMemory::new(&work);
        let tip = commit(&work, "first\n", None);
        let before = log.read_marked_log().unwrap().records.len();
        work.fail_once("ls_remote", GitError { args: vec!["ls-remote".into()], code: Some(128), stderr: "unexpected read".into() });
        log.fail_once("read_marked_log", OplogError::Malformed { line: None, reason: "unexpected read".into() });
        assert_eq!(push_branch(&work, &log, REMOTE, push_plan(refname, &tip), ACTOR),
            BranchPush::Failed { reason: format!("{refname} is not a branch") }, "{refname}");
        assert!(work.ls_remote(REMOTE, &[]).is_err(), "{refname}");
        assert!(log.read_marked_log().is_err(), "{refname}");
        assert_eq!(remote_id(&work, REMOTE, refname), None, "{refname}");
        assert_eq!(log.read_marked_log().unwrap().records.len(), before, "{refname}");
    }
}
