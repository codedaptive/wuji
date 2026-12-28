// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use wuji_api::LogOps;
use wuji_types::{ChangeId, HotfixJudged, OpPhase, RefMove};

fn publish_hotfix(case: &str) {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let h = if case == "trailer" {
        fx.hotfix_with_message("hotfix\n\nWuji-Change-Id: klmnopqrstuvwxyzklmnopqrstuvwxyz\n")
    } else { fx.hotfix() };
    assert_eq!(publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, &h).unwrap(),
        HotfixJudged::Published { origin: h.clone(), integration_followed: true, pushed: true });
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.branch("integration"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.landing(), None);
    let records = log.read_op_log().unwrap().records;
    let op = records.iter().find(|r| r.kind == "publish-hotfix" && r.phase == OpPhase::Done).unwrap();
    assert_eq!(op.moves.len(), 2);
    for name in ["refs/heads/main", "refs/heads/integration"] {
        assert!(op.moves.contains(&RefMove { refname: name.into(), old: Some(fx.base.clone()), new: h.clone() }));
    }
    let push = records.iter().find(|r| r.kind == "publish-push" && r.phase == OpPhase::Intent).unwrap();
    assert_eq!(push.key, format!("publish-push:origin:refs/heads/main:{}:{h}", fx.base));
    assert_eq!(push.moves, vec![
        RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: h.clone() },
    ]);
    if case == "trailer" {
        for op in [push, op] {
            assert_eq!(ChangeId::parse(op.reason.split_whitespace().nth(1).unwrap()).unwrap(), ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap());
        }
    }
}

#[test]
fn hotfix_pushes_and_moves_branches() { publish_hotfix("normal"); }
#[test]
fn hotfix_trailer_change_id_is_used_for_push_and_publish() { publish_hotfix("trailer"); }
