// codechi:test rit
//! A hotfix replay pauses only the conflicting zone.

use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::plain_git::{commit, tree};
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{after_hotfix_pausing, publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome, ZoneMove, ZoneRequests};
use std::path::{Path, PathBuf};

#[test]
fn conflicting_zone_pauses_while_clean_zone_moves() {
    let fx = Fixture::new();
    let conflict = commit(&fx.git, &tree(&fx.git, &[("a.txt", "zone\n")]),
        std::slice::from_ref(&fx.base), "conflict\n");
    let clean = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("clean.txt", "clean\n")]),
        std::slice::from_ref(&fx.base), "clean\n");
    fx.set_ref("refs/heads/zone/conflict", &conflict);
    fx.set_ref("refs/heads/zone/clean", &clean);
    let hotfix = commit(&fx.git, &tree(&fx.git, &[("a.txt", "hotfix\n")]),
        std::slice::from_ref(&fx.base), "hotfix\n");
    record(&fx.git, "hotfix-proof", &hotfix);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE),
        Some(&hotfix_rule()), &hotfix).unwrap(), HotfixJudged::Checked(CheckedPublish::Done(
        HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: true, pushed: true })));
    let zones = [ZoneRequests { zone: "conflict".into(), requests: vec![] },
        ZoneRequests { zone: "clean".into(), requests: vec![] }];
    let (moves, pauses) = after_hotfix_pausing(&fx.git, &refs(), &zones, ACTOR,
        &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(moves.len(), 2);
    assert!(moves.iter().all(|m| m.settled.is_empty()));
    assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: "conflict".into(), tip: conflict.clone(),
        commit: conflict.clone(), files: vec![PathBuf::from("a.txt")] });
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    assert_eq!((&pause.zone, &pause.tip, &pause.origin, &pause.commit, &pause.replayed_tip),
        (&"conflict".to_string(), &conflict, &hotfix, &conflict, &hotfix));
    assert_eq!(pause.files, vec![PathBuf::from("a.txt")]);
    assert!(pause.remaining.is_empty() && pause.mapped.is_empty() && pause.deletes.is_empty() && pause.writes.is_empty());
    assert_eq!(fx.branch("zone/conflict"), conflict);
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/conflict/{conflict}")).unwrap(), None);
    let ZoneMove::Moved { zone, old, new, rebase } = &moves[1].answer else { panic!("expected clean move: {moves:?}") };
    assert_eq!((zone.as_str(), old, rebase), ("clean", &clean, &vec![]));
    assert_eq!(fx.branch("zone/clean"), *new);
    assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![hotfix]);
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/clean/{clean}")).unwrap(), Some(new.clone()));
}
