// codechi:test zit
use crate::fixture::{commit, hotfix_rule, record, refs, rule, Fixture, ACTOR, NOT_GUARDED};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_hotfix_pausing, publish_hotfix_recorded};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    CheckedPublish, HotfixJudged, HotfixOutcome, MappedCommit, MappedReplay, Receipts, ReplayResult, Settled, ZoneMove,
    ZoneRequests,
};

#[test]
fn conflicting_zone_pauses_while_clean_zone_moves() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let conflict = commit(&fx.git, &[("a.txt", "zone\n")], std::slice::from_ref(&fx.base), "conflict\n");
    let clean = commit(&fx.git, &[("a.txt", "base\n"), ("clean.txt", "clean\n")], std::slice::from_ref(&fx.base), "clean\n");
    fx.set_ref("refs/heads/zone/conflict", &conflict);
    fx.set_ref("refs/heads/zone/clean", &clean);
    let hotfix = commit(&fx.git, &[("a.txt", "hotfix\n")], std::slice::from_ref(&fx.base), "hotfix\n");
    record(&fx.git, &log, "hotfix-proof", &hotfix);
    assert_eq!(publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&rule()), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: true, pushed: true })));
    let replayed = commit(&fx.git, &[("a.txt", "hotfix\n"), ("clean.txt", "clean\n")], std::slice::from_ref(&hotfix), "clean\n");
    let tree = fx.git.commit_info(&hotfix).unwrap().tree;
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result: ReplayResult::Conflicted {
        commit: conflict.clone(), replayed_tip: hotfix.clone(), remaining: vec![], tree, files: vec![PathBuf::from("a.txt")],
    }, mapped: vec![] }, settled: vec![] })));
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay { result: ReplayResult::Clean(replayed.clone()),
        mapped: vec![MappedCommit { source: clean.clone(), replayed: replayed.clone() }] }, settled: vec![] })));
    let zones = [ZoneRequests { zone: "conflict".into(), requests: vec![] }, ZoneRequests { zone: "clean".into(), requests: vec![] }];
    let (moves, pauses) = after_hotfix_pausing(&fx.git, &log, &join, &refs(), &zones, ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayMapped { base: fx.base.clone(), tip: "refs/heads/zone/conflict".into(), onto: hotfix.clone() },
        JoinCall::ReplayMapped { base: fx.base.clone(), tip: "refs/heads/zone/clean".into(), onto: hotfix.clone() },
    ]);
    assert_eq!(moves.len(), 2);
    assert!(moves.iter().all(|m| m.settled.is_empty()));
    assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: "conflict".into(), tip: conflict.clone(), commit: conflict.clone(), files: vec![PathBuf::from("a.txt")] });
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    assert_eq!((&pause.zone, &pause.tip, &pause.origin, &pause.commit, &pause.replayed_tip), (&"conflict".to_string(), &conflict, &hotfix, &conflict, &hotfix));
    assert_eq!(pause.files, vec![PathBuf::from("a.txt")]);
    assert!(pause.remaining.is_empty() && pause.mapped.is_empty() && pause.deletes.is_empty() && pause.writes.is_empty());
    assert_eq!(fx.branch("zone/conflict"), conflict);
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/conflict/{conflict}")).unwrap(), None);
    assert_eq!(moves[1].answer, ZoneMove::Moved { zone: "clean".into(), old: clean.clone(), new: replayed.clone(), rebase: vec![] });
    assert_eq!(fx.branch("zone/clean"), replayed);
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/clean/{clean}")).unwrap(), Some(replayed));
}
