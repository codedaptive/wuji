// codechi:test rit
//! Pauses from real after-publish replays, including the linked worktree's pause file.

use crate::fixture::{deleted, land_and_publish, record_ref, refs, replayed, zone, Fixture, ACTOR, B_FILES, C_FILES, PUBLISHED, PUBLISHED_FILES};
use crate::plain_git::{commit, plain, tree};
use join::{MappedCommit, Receipts};
use land::{after_publish_pausing, pause_zone_replay, ZoneMove, ZoneReplayPause};
use oplog::RefMove;
use std::path::{Path, PathBuf};

#[test]
fn conflicting_zone_answers_pause_and_writes_it_in_its_worktree() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let tip = fx.join_onto("c", &fx.base, &C_FILES, "c work");
    let origin = fx.publish();
    let record = record_ref("c", &tip);
    let (moves, pauses) = after_publish_pausing(
        &fx.git, &refs(), &zone(PUBLISHED, vec![]), &[zone("c", vec![])], ACTOR,
        &Receipts(&|_: &Path| false),
    ).unwrap();
    assert_eq!(moves.len(), 2);
    assert!(moves.iter().all(|m| m.settled.is_empty()));
    assert_eq!(moves[1].answer, ZoneMove::Conflicted {
        zone: "c".into(), tip: tip.clone(), commit: tip.clone(), files: vec![PathBuf::from("a.txt")],
    });
    let [pause]: &[ZoneReplayPause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    assert_eq!((&pause.zone, &pause.tip, &pause.origin, &pause.commit, &pause.replayed_tip),
        (&"c".to_string(), &tip, &origin, &tip, &origin));
    assert_eq!(pause.files, vec![PathBuf::from("a.txt")]);
    assert!(pause.remaining.is_empty() && pause.mapped.is_empty() && pause.deletes.is_empty() && pause.writes.is_empty());
    let conflicted = fx.file(&pause.tree, "a.txt");
    assert!(conflicted.contains("<<<<<<<") && conflicted.contains("TWO") && conflicted.contains("two-c") && conflicted.contains(">>>>>>>"));
    assert_eq!(fx.branch("zone/c"), tip);
    assert_eq!(fx.git.read_ref(&record).unwrap(), None);
    assert!(fx.after_publish_records().iter().flat_map(|op| &op.moves).all(|m| m.refname != "refs/heads/zone/c" && m.refname != record));

    let folder = fx.git.repo.join("linked");
    plain(&fx.git.repo, &["worktree", "add", "--detach", folder.to_str().unwrap(), tip.as_str()], &[]);
    let path = fx.common.join("worktrees/linked/wuji-zone-replay.json");
    assert_eq!(pause_zone_replay(&fx.git, &folder, pause).unwrap(), path);
    let text = format!(concat!("{{\"zone\":\"c\",\"tip\":\"{}\",\"origin\":\"{}\",\"commit\":\"{}\",",
        "\"replayed_tip\":\"{}\",\"tree\":\"{}\",\"files\":[\"a.txt\"],\"resolved\":[],\"remaining\":[],",
        "\"mapped\":[],\"deletes\":[],\"writes\":[],\"files_written\":false}}\n"), tip, origin, tip, origin, pause.tree);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    let mut replacement = pause.clone();
    replacement.zone = "other".into();
    assert_eq!(pause_zone_replay(&fx.git, &folder, &replacement).unwrap(), path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text.replacen("\"zone\":\"c\"", "\"zone\":\"other\"", 1));
}

#[test]
fn later_conflict_keeps_mapping_remaining_and_unwritten_record() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let first = fx.join_onto("c", &fx.base, &B_FILES, "first");
    let second = fx.join_onto("c", &first, &[("a.txt", "one\ntwo-c\nthree\n"), ("b.txt", "b\n")], "second");
    let third = fx.join_onto("c", &second, &[("a.txt", "one\ntwo-c\nthree\n"), ("b.txt", "b\n"), ("later.txt", "later\n")], "third");
    let origin = fx.publish();
    let (moves, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]),
        &[zone("c", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(moves[1].answer, ZoneMove::Conflicted { zone: "c".into(), tip: third.clone(),
        commit: second.clone(), files: vec![PathBuf::from("a.txt")] });
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    assert_eq!((&pause.zone, &pause.tip, &pause.origin, &pause.commit), (&"c".to_string(), &third, &origin, &second));
    assert_eq!(pause.files, vec![PathBuf::from("a.txt")]);
    assert_eq!(pause.remaining, vec![third.clone()]);
    assert_eq!(pause.mapped, vec![MappedCommit { source: first.clone(), replayed: pause.replayed_tip.clone() }]);
    assert_eq!(fx.git.commit_info(&pause.replayed_tip).unwrap().parents, vec![origin.clone()]);
    assert_eq!(fx.file(&pause.replayed_tip, "b.txt"), "b\n");
    assert_eq!(fx.file(&pause.replayed_tip, "a.txt"), "one\nTWO\nthree\n");
    assert!(pause.deletes.is_empty());
    let record = record_ref("c", &first);
    assert_eq!(pause.writes, vec![RefMove { refname: record.clone(), old: None, new: pause.replayed_tip.clone() }]);
    assert_eq!(fx.git.read_ref(&record).unwrap(), None);
    assert_eq!(fx.branch("zone/c"), third);
}

#[test]
fn publishing_zone_conflict_carries_deletes_without_deleting_records() {
    let fx = Fixture::new();
    let replay = replayed(&fx);
    let record = record_ref(PUBLISHED, &replay.a1);
    let tip = fx.join_onto(PUBLISHED, &replay.a1_replayed,
        &[("a.txt", "one\nLOCAL\nthree\n"), ("b.txt", "b\n"), ("p.txt", "published\n")], "later join");
    let published = land_and_publish(&fx, &replay.land_squash);
    let origin = commit(&fx.git, &tree(&fx.git,
        &[("a.txt", "one\nREMOTE\nthree\n"), ("b.txt", "b\n"), ("p.txt", "published\n")]),
        std::slice::from_ref(&published), "later origin\n");
    fx.set_ref("refs/heads/main", &origin);
    let before = fx.after_publish_records();
    let (moves, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &[],
        ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: PUBLISHED.into(), tip: tip.clone(),
        commit: tip.clone(), files: vec![PathBuf::from("a.txt")] });
    let [pause] = pauses.as_slice() else { panic!("expected one pause: {pauses:?}") };
    assert_eq!(pause.deletes, vec![deleted(&record, &replay.a1_replayed)]);
    assert_eq!(fx.git.read_ref(&record).unwrap(), Some(replay.a1_replayed));
    assert_eq!(fx.branch("zone/land"), tip);
    assert_eq!(fx.after_publish_records(), before);
}

#[test]
fn clean_zone_moves_without_a_pause() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let tip = fx.join_onto("b", &fx.base, &B_FILES, "b work");
    let origin = fx.publish();
    let (moves, pauses) = after_publish_pausing(&fx.git, &refs(), &zone(PUBLISHED, vec![]),
        &[zone("b", vec![])], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert!(pauses.is_empty());
    let ZoneMove::Moved { zone, old, new, rebase } = &moves[1].answer else { panic!("expected moved zone: {moves:?}") };
    assert_eq!((zone.as_str(), old, rebase), ("b", &tip, &vec![]));
    assert!(moves[1].settled.is_empty());
    assert_eq!(fx.branch("zone/b"), *new);
    assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![origin]);
    assert_eq!(fx.file(new, "a.txt"), "one\nTWO\nthree\n");
    assert_eq!(fx.file(new, "b.txt"), "b\n");
    assert_eq!(fx.git.read_ref(&record_ref("b", &tip)).unwrap(), Some(new.clone()));
}
