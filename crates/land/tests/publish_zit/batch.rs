// codechi:test zit
use crate::fixture::{commit, refs, Fixture, ACTOR, ID_A, NOT_GUARDED, SQUASH_FILES, SQUASH_REF};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use crate::require_publish_done::require_publish_done;
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, publish_with_push_judged_recorded, BatchLandAnswer, PublishAnswer, Squash};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{ChangeId, Oid, Op, OpPhase, Receipts, RefMove};

const ID_B: &str = "zyxwvutsrqponmlkzyxwvutsrqponmlk";
const REF_B: &str = "refs/wuji/squash/other";

fn batch() -> (Fixture, Oid, Oid, Oid) {
    let fx = Fixture::new();
    let first = fx.squash(&fx.base, &SQUASH_FILES);
    let second = Squash {
        commit: commit(&fx.git, &[("a.txt", "base\n"), ("b.txt", "second\n")], std::slice::from_ref(&fx.base), &format!("other squash\n\nWuji-Change-Id: {ID_B}\nWuji-Zone: other\n")),
        change_id: ChangeId::parse(ID_B).unwrap(), source: fx.base.clone(), requests: vec!["r1".into()],
    };
    let tip = commit(&fx.git, &[("a.txt", "base\n"), ("b.txt", "second\n"), ("s.txt", "squash\n")], &[first.commit.clone(), second.commit.clone()], &format!("land {ID_B} (other)\n"));
    fx.set_ref(SQUASH_REF, &first.commit);
    fx.set_ref(REF_B, &second.commit);
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let receipts = Receipts(&|_: &Path| false);
    assert_eq!(land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &first, ACTOR, Some(&REQUIRE_NONE), &receipts).map(require_evidence_done).unwrap(), BatchLandAnswer::Landed { integration: first.commit.clone() });
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &second, ACTOR, Some(&REQUIRE_NONE), &receipts).map(require_evidence_done).unwrap() else { panic!("the second member must land") };
    let (made, wanted) = (fx.git.commit_info(&merge).unwrap(), fx.git.commit_info(&tip).unwrap());
    assert_eq!((made.tree, made.parents, made.message), (wanted.tree, wanted.parents, wanted.message));
    drop(join);
    drop(log);
    (fx, first.commit, second.commit, merge)
}

#[test]
fn resquashed_member_is_kept_and_other_member_is_deleted() {
    let (fx, _, _, tip) = batch();
    let log = LogMemory::new(&fx.git);
    fx.set_ref(REF_B, &fx.base);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: tip });
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(fx.git.read_ref(REF_B).unwrap(), Some(fx.base.clone()));
}

#[test]
fn repeat_after_first_squash_cleanup_deletes_the_second_once() {
    let (fx, first, _, tip) = batch();
    let log = LogMemory::new(&fx.git);
    fx.push_remote_main(&tip);
    fx.set_ref("refs/heads/main", &tip);
    let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    let op = Op { op_id: "batch-cleanup-first".into(), key: "batch-cleanup-first".into(), kind: "publish-squash".into(), actor: ACTOR.into(), reason: format!("publish-squash {ID_A} first member"), at: 946_684_800, moves: vec![RefMove { refname: SQUASH_REF.into(), old: Some(first), new: zero }] };
    log.apply(&op).unwrap();
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).map(require_publish_done).unwrap().answer, PublishAnswer::Published { origin: tip });
    assert_eq!(fx.git.read_ref(REF_B).unwrap(), None);
    assert_eq!(fx.landing_json(), None);
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records.iter().filter(|r| r.kind == "publish-squash" && r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 2);
    assert_eq!(done[0].moves[0].refname, SQUASH_REF);
    assert_eq!(done[1].moves[0].refname, REF_B);
    assert!(done[1].reason.starts_with(&format!("publish-squash {ID_B} ")));
}
