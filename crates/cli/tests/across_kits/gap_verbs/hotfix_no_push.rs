// codechi:test rit
//! SPEC-land 11 push-off RIT: CLI publish-hotfix --no-push -> Land open-intent refusal -> real Oplog/Gitio state.
//! Public Oplog opens the durable remote intent; no fabricated result and no kill/sleep/platform restriction.
use wuji_api::LogOps;
use crate::{evidence::Guarded, support::write_fixture_rule};
use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{Op, RefMove, RemoteIntentOutcome};

#[test]
fn hotfix_no_push_refuses_an_open_hotfix_intent_without_changing_state_then_push_on_can_finish() {
    let g = Guarded::new();
    write_fixture_rule(g.h.f.git.repo(), &g.h.f.init_args,
        &["--require-land", "approval", "--require-publish", "ccjin-proven", "--require-hotfix", "hotfix-reviewed"]).unwrap();
    let fix = g.candidate();
    let evidence_ref = g.record("hotfix-reviewed", &fix);
    let evidence = g.h.f.git.read_ref(&evidence_ref).unwrap().unwrap();
    // publish_push_op's durable key: the same builder is used for a batch publish and a hotfix push.
    let op = Op {
        op_id: "rit-hotfix-open-push".into(),
        key: format!("publish-push:origin:refs/heads/main:{}:{fix}", g.h.f.base),
        kind: "publish-push".into(), actor: "hotfix-no-push-setup".into(),
        reason: "hotfix push interrupted before reaching the remote".into(), at: 1_700_000_000,
        moves: vec![
            RefMove { refname: "refs/heads/main".into(), old: Some(g.h.f.base.clone()), new: fix.clone() },
            RefMove { refname: evidence_ref.clone(), old: None, new: evidence.clone() },
        ],
    };
    g.h.locked(|| {
        let opened = oplog::Log::new(&g.h.f.git, oplog_files::Files::at(&g.h.f.common).store()).open_remote_intent(&op, "origin").unwrap();
        assert!(matches!(opened, RemoteIntentOutcome::Opened(_)), "{opened:?}");
    });
    let log = oplog::read_marked_log_in(oplog_files::Files::at(&g.h.f.common).store()).unwrap().records;
    let intent = log.iter().find(|item| item.record.op_id == op.op_id).unwrap();
    assert_eq!(intent.remote.as_deref(), Some("origin"));
    assert_eq!(intent.record.phase, wuji_types::OpPhase::Intent);
    assert_eq!(intent.record.moves, op.moves);
    let before = g.observe();
    let refused = g.app(&["publish-hotfix", fix.as_str(), "--no-push"], 3, "refused");
    assert!(refused.text("next").contains(&format!("ccwuji publish-hotfix {fix}")));
    assert!(!refused.text("next").contains("--no-push"));
    assert_eq!(g.observe(), before, "no ref, intent, remote, index, landing state or file may change");
    let records = oplog::read_op_log_in(oplog_files::Files::at(&g.h.f.common).store()).unwrap().records;
    assert!(wuji_types::open_intents(&records).iter().any(|record| record.op_id == op.op_id));
    let remote = Git::new(&g.h.bare);
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(g.h.f.base.clone()));
    let done = g.app(&["publish-hotfix", fix.as_str()], 0, "published");
    assert!(done.flag("pushed"));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(fix.clone()));
    assert_eq!(remote.read_ref(&evidence_ref).unwrap(), Some(evidence));
    assert_eq!(g.h.f.git.read_ref("refs/heads/main").unwrap(), Some(fix.clone()));
    assert_eq!(g.h.f.git.read_ref("refs/heads/integration").unwrap(), Some(fix));
    let records = oplog::read_op_log_in(oplog_files::Files::at(&g.h.f.common).store()).unwrap().records;
    assert!(!wuji_types::open_intents(&records).iter().any(|record| record.op_id == op.op_id));
}
