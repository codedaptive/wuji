// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::require_none::REQUIRE_NONE;
use land::{publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome};
use oplog::{read_op_log, ChangeId, OpPhase, RefMove};

#[test]
fn hotfix_trailer_change_id_is_used_for_push_and_publish() {
    let fx = Fixture::new();
    let h = fx.hotfix_with_message("hotfix\n\nWuji-Change-Id: klmnopqrstuvwxyzklmnopqrstuvwxyz\n");
    record(&fx.git, "hotfix-proof", &h);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h, integration_followed: true, pushed: true })));
    let records = read_op_log(&fx.common).unwrap().records;
    for (kind, phase) in [("publish-push", OpPhase::Intent), ("publish-hotfix", OpPhase::Done)] {
        let op = records.iter().find(|r| r.kind == kind && r.phase == phase).unwrap();
        let change_id = ChangeId::parse(op.reason.split_whitespace().nth(1).unwrap()).unwrap();
        assert_eq!(change_id, ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap(), "{kind}");
    }
}

#[test]
fn hotfix_pushes_evidence_and_moves_both_branches_in_one_op() {
    let fx = Fixture::new();
    let h = fx.hotfix();
    let evidence = record(&fx.git, "hotfix-proof", &h);
    let evidence_ref = format!("refs/wuji/evidence/{h}/hotfix-proof");
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.branch("integration"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.remote.read_ref(&evidence_ref).unwrap(), Some(evidence.clone()));
    assert_eq!(fx.landing(), None);
    let records = read_op_log(&fx.common).unwrap().records;
    let op = records.iter().find(|r| r.kind == "publish-hotfix" && r.phase == OpPhase::Done).unwrap();
    assert_eq!(op.moves.len(), 2);
    for name in ["refs/heads/main", "refs/heads/integration"] {
        assert!(op.moves.contains(&RefMove { refname: name.into(), old: Some(fx.base.clone()), new: h.clone() }));
    }
    let push = records.iter().find(|r| r.kind == "publish-push" && r.phase == OpPhase::Intent).unwrap();
    assert_eq!(push.key, format!("publish-push:origin:refs/heads/main:{}:{h}", fx.base));
    assert_eq!(push.moves, vec![
        RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: h.clone() },
        RefMove { refname: evidence_ref, old: None, new: evidence },
    ]);
}
