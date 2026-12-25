// codechi:test rit
#![cfg(unix)]
use super::publish_world::{commit, record, refs, World, ACTOR, INTEGRATION, MAIN};
use super::support::REQUIRE_NONE;
use crate::support::{with_land_log, write, write_hook};
use land::publish_hotfix_recorded;
use wuji_api::{GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{open_intents, HotfixJudged, HotfixRefusal, HotfixRule, OpPhase, PushRefusal};

fn refused(fx: World, guarded: bool, expected: HotfixRefusal, phases: &[OpPhase]) {
    let hotfix = commit(&fx.git, Some(&fx.base), Some(("hotfix.txt", "fix\n")), "hotfix\n");
    record(&fx.git, "hotfix-proof", &hotfix);
    let rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    let answer = with_land_log(&fx.git, |log| {
        with_land_log(&fx.remote, |remote_log| {
            let origin = guarded.then_some((&fx.remote, remote_log));
            publish_hotfix_recorded(
                &fx.git, log, origin, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&rule), &hotfix,
            )
        })
    }).unwrap();
    assert_eq!(answer, HotfixJudged::PushRefused { refname: MAIN.into(), refusal: expected });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), fx.base);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), fx.base);
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), fx.base);
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = oplog::read_op_log_in(oplog_files::Files::at(&fx.common).store()).unwrap().records;
    let push: Vec<_> = records.iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(push.iter().map(|r| r.phase).collect::<Vec<_>>(), phases);
    if let [intent, closed] = push.as_slice() {
        assert_eq!(intent.op_id, closed.op_id);
    }
    assert!(open_intents(&records).is_empty());
    assert!(records.iter().all(|r| r.kind != "publish-hotfix"));
}

#[test]
fn remote_hook_refuses_hotfix_push() {
    let fx = World::new();
    write_hook(fx.remote.repo(), "pre-receive", b"#!/bin/sh\nexit 1\n");
    refused(fx, false, HotfixRefusal::Push(PushRefusal::Hook), &[OpPhase::Intent, OpPhase::Failed]);
}

#[test]
fn origin_rule_refuses_a_hotfix_lacking_the_origins_evidence() {
    let fx = World::new();
    fx.guard(r#"{"land":[],"publish":["publish-proof"],"hotfix":["other-proof"]}"#);
    refused(fx, true, HotfixRefusal::Guard("the origin's rule lacks publish-proof".into()), &[]);
}

#[test]
fn origin_hook_refusal_after_the_intent_is_carried_as_guard() {
    let fx = World::new();
    fx.guard(r#"{"land":[],"publish":["publish-proof"],"hotfix":["hotfix-proof"]}"#);
    write_hook(
        &fx.remote.repo().join("own"),
        "reference-transaction",
        b"#!/bin/sh\nif [ \"$1\" = prepared ] && grep -q ' refs/heads/main$'; then\n  echo \"origin's own hook keeps main\" >&2\n  exit 1\nfi\n",
    );
    write(
        fx.remote.repo(),
        "wuji/guard.json",
        br#"{"origin_branch":"main","integration_branch":"integration","remote":"origin","chain":"own/hooks"}"#,
    );
    refused(
        fx, true, HotfixRefusal::Guard("origin's own hook keeps main".into()), &[OpPhase::Intent, OpPhase::Failed],
    );
}
