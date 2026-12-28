// codechi:test rit
use super::publish_world::{publish, World, INTEGRATION, MAIN, SQUASH_REF};
use crate::support::write_hook;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{
    HotfixRefusal, OpPhase, OpResult, PublishError, PublishJudged, PublishRecordedError,
    PushRefusal, RefMove,
};

#[test]
fn a_push_refused_with_the_remote_still_at_expected_is_push_refused_and_keeps_the_landing() {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    write_hook(fx.remote.repo(), "pre-receive", b"#!/bin/sh\nexit 1\n");
    let result = publish(&fx.git, None, false);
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
    let outcome = publish(&fx.git, None, false).unwrap();
    assert_eq!(outcome, PublishJudged::OriginMoved { found: moved.clone() });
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

#[test]
fn publish_push_intent_moves_only_main() {
    let fx = World::new();
    let squash = fx.land(&fx.base);
    let outcome = publish(&fx.git, None, false).unwrap();
    assert_eq!(outcome, PublishJudged::Published { origin: squash.clone(), pushed: true });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), squash);
    let pushes = fx.pushes();
    assert_eq!(pushes[0].record.phase, OpPhase::Intent);
    assert_eq!(pushes[0].record.moves, vec![
        RefMove { refname: MAIN.into(), old: Some(fx.base), new: squash },
    ]);
}

#[test]
fn a_moved_remote_is_taken_in() {
    let fx = World::new();
    fx.land(&fx.base);
    let (_, moved) = fx.other_push("main");
    let outcome = publish(&fx.git, None, false).unwrap();
    assert_eq!(outcome, PublishJudged::OriginMoved { found: moved.clone() });
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), moved);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
}

#[cfg(unix)]
#[test]
fn publishes_into_guarded_origin() {
    use crate::support::with_land_log;
    use std::fs;

    let fx = World::new();
    let new = fx.land(&fx.base);
    fx.guard();
    let common = fx.remote.common_dir().unwrap();
    let paths = ["wuji/guard.json", "wuji/config.json", "hooks/reference-transaction"];
    let before = paths.map(|path| fs::read(common.join(path)).unwrap());
    let result = with_land_log(&fx.remote, |log| publish(&fx.git, Some((&fx.remote, log)), false));
    let expected = PublishJudged::Published { origin: new.clone(), pushed: true };
    assert_eq!(result.unwrap(), expected);
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), new);
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = crate::support::with_store(&common, oplog::read_op_log_in).unwrap().records;
    let done = |kind: &str| records.iter().filter(|r| r.kind == kind && r.phase == OpPhase::Done).collect::<Vec<_>>();
    let received = done("publish-received");
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].moves, vec![RefMove { refname: MAIN.into(), old: Some(fx.base), new: new.clone() }]);
    assert_eq!(done("incoming-cleared").len(), 1);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), new);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
    assert_eq!(paths.map(|path| fs::read(common.join(path)).unwrap()), before);
}
