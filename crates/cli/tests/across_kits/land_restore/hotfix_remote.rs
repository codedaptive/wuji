// codechi:test rit
#![cfg(unix)]
use super::publish_world::{commit, record, refs, World, ACTOR, INTEGRATION, MAIN};
use super::support::REQUIRE_NONE;
use crate::support::{with_land_log, write_hook};
use land::{publish_hotfix_recorded, HotfixJudged, HotfixRefusal, HotfixRule};
use wuji_system::System;
use wuji_types::{open_intents, OpPhase, PushRefusal};

fn refused(fx: World, guarded: bool, expected: HotfixRefusal) {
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
    let records = oplog::read_op_log(&fx.common).unwrap().records;
    let push: Vec<_> = records.iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(push.iter().map(|r| r.phase).collect::<Vec<_>>(), [OpPhase::Intent, OpPhase::Failed]);
    assert_eq!(push[0].op_id, push[1].op_id);
    assert!(open_intents(&records).is_empty());
    assert!(records.iter().all(|r| r.kind != "publish-hotfix"));
}

#[test]
fn remote_hook_refuses_hotfix_push() {
    let fx = World::new();
    write_hook(&fx.remote.repo, "pre-receive", b"#!/bin/sh\nexit 1\n");
    refused(fx, false, HotfixRefusal::Push(PushRefusal::Hook));
}

#[test]
fn guarded_origin_hook_refusal() {
    let fx = World::new();
    fx.guard(r#"{"land":[],"publish":["publish-proof"],"hotfix":["hotfix-proof"]}"#);
    let hook = fx.remote.repo.join("hooks/reference-transaction");
    std::fs::rename(&hook, hook.with_extension("guard")).unwrap();
    write_hook(&fx.remote.repo, "reference-transaction", br#"#!/bin/sh
updates=$(cat)
printf '%s\n' "$updates" | "$0.guard" "$@" || exit $?
if [ "$1" = prepared ]; then
  while read -r old new ref; do
    if [ "$ref" = refs/heads/main ]; then
      echo 'origin guard refused main' >&2
      exit 1
    fi
  done <<EOF
$updates
EOF
fi
exit 0
"#);
    refused(fx, true, HotfixRefusal::Guard("origin guard refused main".into()));
}
