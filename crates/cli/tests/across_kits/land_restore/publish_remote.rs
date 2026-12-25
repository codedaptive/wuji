// codechi:test rit
use super::publish_world::{publish, record, World, INTEGRATION, MAIN, SQUASH_REF};
use super::support::{require_publish_done, REQUIRE_NONE};
use crate::support::{raw, write_hook};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{
    EvidenceRule, HotfixRefusal, OpPhase, OpResult, PublishAnswer, PublishError, PublishOutcome, PublishRecordedError,
    PushRefusal, RefMove,
};

#[test]
fn a_push_refused_with_the_remote_still_at_expected_is_push_refused_and_keeps_the_landing() {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    write_hook(fx.remote.repo(), "pre-receive", b"#!/bin/sh\nexit 1\n");
    let result = publish(&fx.git, None, false, &REQUIRE_NONE);
    assert!(matches!(&result, Err(PublishRecordedError::Publish(PublishError::PushRefused {
        refname, refusal: HotfixRefusal::Push(PushRefusal::Hook),
    })) if refname == MAIN), "{result:?}");
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), fx.base);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), fx.base);
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), squash);
    fx.assert_state(&squash, &fx.base, &squash);
}

#[test]
fn a_remote_moved_while_the_push_was_refused_answers_origin_moved() {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    let (_, moved) = fx.other_push("other");
    let script = format!(
        "#!/bin/sh\nset -e\nunset GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES\n\
         git update-ref refs/heads/main {moved} {}\nexit 1\n", fx.base
    );
    write_hook(fx.remote.repo(), "pre-receive", script.as_bytes());
    let outcome = require_publish_done(publish(&fx.git, None, false, &REQUIRE_NONE).unwrap());
    assert_eq!(outcome.answer, PublishAnswer::OriginMoved { found: moved.clone() });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), moved);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), moved);
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), moved);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash));
    let pushes = fx.pushes();
    let [intent, failed] = pushes.as_slice() else { panic!("{pushes:?}") };
    assert_eq!(intent.remote.as_deref(), Some("origin"));
    assert_eq!(failed.remote.as_deref(), Some("origin"));
    assert_eq!(intent.record.op_id, failed.record.op_id);
    assert_eq!(intent.record.phase, OpPhase::Intent);
    assert_eq!(intent.record.result, None);
    assert_eq!(failed.record.phase, OpPhase::Failed);
    assert_eq!(failed.record.result, Some(OpResult::NotMoved { refs: vec![(MAIN.into(), Some(moved))] }));
}

fn rule() -> EvidenceRule {
    EvidenceRule { land: vec!["approval".into()], publish: vec!["ccjin-proven".into()] }
}

#[test]
fn published_with_both_records_the_remote_holds_them() {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    let (approval_ref, approval) = record(&fx.git, "approval", &squash);
    let (proven_ref, proven) = record(&fx.git, "ccjin-proven", &squash);
    let outcome = require_publish_done(publish(&fx.git, None, false, &rule()).unwrap());
    assert_eq!(outcome, PublishOutcome { answer: PublishAnswer::Published { origin: squash.clone() }, pushed: true });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), squash);
    assert_eq!(raw(&fx.remote, &["for-each-ref", "--format=%(objectname) %(refname)", "refs/wuji/evidence/"]),
        format!("{approval} {approval_ref}\n{proven} {proven_ref}\n").as_bytes());
    let pushes = fx.pushes();
    assert_eq!(pushes[0].record.phase, OpPhase::Intent);
    assert_eq!(pushes[0].record.moves, vec![
        RefMove { refname: MAIN.into(), old: Some(fx.base), new: squash },
        RefMove { refname: approval_ref, old: None, new: approval },
        RefMove { refname: proven_ref, old: None, new: proven },
    ]);
}

#[test]
fn a_moved_remote_with_its_evidence_is_taken_in_with_its_records() {
    let fx = World::new();
    fx.land(&fx.base);
    let (other, moved) = fx.other_push("main");
    raw(&other, &["config", "commit.gpgsign", "false"]);
    raw(&other, &["config", "user.name", "Other"]);
    raw(&other, &["config", "user.email", "other@host"]);
    let (name, evidence) = record(&other, "ccjin-proven", &moved);
    raw(&other, &["push", "origin", &format!("{name}:{name}")]);
    let outcome = require_publish_done(publish(&fx.git, None, false, &rule()).unwrap());
    assert_eq!(outcome, PublishOutcome { answer: PublishAnswer::OriginMoved { found: moved.clone() }, pushed: false });
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), moved);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
    assert_eq!(fx.git.read_ref(&name).unwrap(), Some(evidence));
}

#[cfg(unix)]
#[test]
fn publishes_into_guarded_origin() {
    use crate::support::with_land_log;
    use std::fs;

    let fx = World::new();
    let new = fx.land(&fx.base);
    let (name, evidence) = record(&fx.git, "publish-proof", &new);
    fx.guard(r#"{"land":[],"publish":["publish-proof"]}"#);
    let common = fx.remote.common_dir().unwrap();
    let paths = ["wuji/guard.json", "wuji/config.json", "hooks/reference-transaction"];
    let before = paths.map(|path| fs::read(common.join(path)).unwrap());
    let result = with_land_log(&fx.remote, |log| publish(&fx.git, Some((&fx.remote, log)), false, &REQUIRE_NONE));
    let expected = PublishOutcome { answer: PublishAnswer::Published { origin: new.clone() }, pushed: true };
    assert_eq!(require_publish_done(result.unwrap()), expected);
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), new);
    assert_eq!(fx.remote.read_ref(&name).unwrap().unwrap(), evidence);
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = oplog::read_op_log_in(oplog_files::Files::at(&common).store()).unwrap().records;
    let done = |kind: &str| records.iter().filter(|r| r.kind == kind && r.phase == OpPhase::Done).collect::<Vec<_>>();
    let fetched = done("evidence-fetched");
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0].moves, vec![RefMove { refname: name, old: None, new: evidence }]);
    let received = done("publish-received");
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].moves, vec![RefMove { refname: MAIN.into(), old: Some(fx.base), new: new.clone() }]);
    assert_eq!(done("incoming-cleared").len(), 1);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), new);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
    assert_eq!(paths.map(|path| fs::read(common.join(path)).unwrap()), before);
}
