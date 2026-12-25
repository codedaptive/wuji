// codechi:test zit
use crate::fixture::{fix, refs, without, Fixture, ACTOR, SQUASH_REF, ZONE, ZONE_REF};
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_settling, squash_part_with_commit_hooks_settling, SquashAnswer, SquashPartAnswer, ZoneMove, ZoneRequests};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{MappedCommit, MappedReplay, MergeTreeOutcome, OpPhase, Receipts, ReplayResult, Settled};

#[test]
fn without_middle_reorders_and_records_the_taken_work() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "held", "held\n", "held");
    let later = fx.commit(&held, "later", "later\n", "later");
    fx.set_ref(ZONE_REF, &later);
    let replayed_later = fx.commit(&first, "later", "later\n", "later");
    let replayed_held = fx.commit(&replayed_later, "held", "held\n", "held");
    for (source, replayed) in [(&later, &replayed_later), (&held, &replayed_held)] {
        join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
            result: ReplayResult::Clean(replayed.clone()),
            mapped: vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }],
        }, settled: vec![] })));
    }
    let answer = fx.part(&log, &join, &without(&["held"]));
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(zone_old, later);
    assert_eq!(zone_new, replayed_held);
    assert_eq!(squash.source, replayed_later);
    assert_eq!(squash.requests, vec!["one", "later"]);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(zone_new.clone()));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit.clone()));
    let records = log.read_op_log().unwrap().records;
    let done: Vec<_> = records.iter().filter(|r| r.kind == "land-squash-part" && r.phase == OpPhase::Done).collect();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].moves[0].refname, SQUASH_REF);
    assert_eq!(done[0].moves[1].refname, ZONE_REF);
    for (old, new) in [(&held, &replayed_held), (&later, &replayed_later)] {
        assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/land/{old}")).unwrap(), Some(new.clone()));
    }
    assert_eq!(fx.part(&log, &join, &without(&["held"])), SquashPartAnswer::Squashed(SquashAnswer::Same(squash.clone())));
    assert_eq!(log.read_op_log().unwrap().records, records);
    fx.set_ref("refs/heads/main", &squash.commit);
    let kept = fx.commit(&squash.commit, "held", "held\n", "held");
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Clean(kept.clone()),
        mapped: vec![MappedCommit { source: replayed_held.clone(), replayed: kept.clone() }],
    }, settled: vec![] })));
    let zone = ZoneRequests { zone: ZONE.into(), requests: vec![] };
    let moves = after_publish_settling(&fx.git, &log, &join, &refs(), &zone, &[], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayMappedById { base: held.clone(), tip: later.clone(), onto: first.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: held.clone(), onto: replayed_later.clone() },
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&replayed_later).unwrap().tree) },
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&replayed_later).unwrap().tree) },
        JoinCall::ReplayMapped { base: replayed_later.clone(), tip: ZONE_REF.into(), onto: squash.commit.clone() },
    ]);
    assert_eq!(moves[0].answer, ZoneMove::Moved { zone: ZONE.into(), old: zone_new, new: kept.clone(), rebase: vec![] });
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(kept.clone()));
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/land/{held}")).unwrap(), Some(kept.clone()));
    let tree = fx.git.tree_of(&kept).unwrap();
    assert!(fx.git.tree_entry(&tree, Path::new("held")).unwrap().is_some());
    assert_eq!(fx.git.commit_info(&kept).unwrap().parents, vec![squash.commit]);
}

#[test]
fn a_later_request_depending_on_held_work_conflicts_without_writes() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "shared", "held\n", "held");
    let later = fx.commit(&held, "shared", "later\n", "later");
    fx.set_ref(ZONE_REF, &later);
    let files = vec![PathBuf::from("shared")];
    join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: later.clone(), replayed_tip: first.clone(), remaining: vec![], tree: fx.git.tree_of(&first).unwrap(), files: files.clone() },
        mapped: vec![],
    }, settled: vec![] })));
    assert_eq!(fx.part(&log, &join, &without(&["held"])), SquashPartAnswer::ReorderConflicted { commit: later.clone(), request: Some("later".into()), files });
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(later));
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    assert!(log.read_op_log().unwrap().records.is_empty());
}

#[test]
fn squash_part_reorders_with_settled_receipts() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "r1");
    let held = fx.commit(&first, "two", "two\n", "r2");
    let later = fx.commit(&held, "three", "three\n", "r3");
    fx.set_ref(ZONE_REF, &later);
    let replayed_later = fx.commit(&first, "three", "three\n", "r3");
    let replayed_held = fx.commit(&replayed_later, "two", "two\n", "r2");
    for (source, replayed, settled) in [(&later, &replayed_later, vec![PathBuf::from("receipts.lock")]), (&held, &replayed_held, vec![])] {
        join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
            result: ReplayResult::Clean(replayed.clone()), mapped: vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }],
        }, settled })));
    }
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = squash_part_with_commit_hooks_settling(&fx.git, &log, &join, &fx.fs, &refs(), ZONE, &without(&["r2"]), ACTOR, None, &Receipts(&matcher)).unwrap();
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayMappedById { base: held.clone(), tip: later.clone(), onto: first.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: held.clone(), onto: replayed_later.clone() },
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&replayed_later).unwrap().tree) },
    ]);
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = result.answer else { panic!("expected reorder: {:?}", result.answer) };
    assert_eq!(zone_old, later);
    assert_eq!(zone_new, replayed_held);
    assert_eq!(squash.requests, vec!["r1", "r3"]);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(zone_new));
}

#[test]
fn fix_reorders_beside_the_source_and_keeps_the_change_id() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash(&log, &join);
    let later = fx.commit(&first, "later", "later\n", "later");
    let fix1 = fx.commit(&later, "fix1", "fix1\n", "fix1");
    fx.set_ref(ZONE_REF, &fix1);
    let replayed_fix = fx.commit(&first, "fix1", "fix1\n", "fix1");
    let replayed_later = fx.commit(&replayed_fix, "later", "later\n", "later");
    for (source, replayed) in [(&fix1, &replayed_fix), (&later, &replayed_later)] {
        join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
            result: ReplayResult::Clean(replayed.clone()), mapped: vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }],
        }, settled: vec![] })));
    }
    let answer = fx.part(&log, &join, &fix("fix1"));
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(zone_old, fix1);
    assert_eq!(zone_new, replayed_later);
    assert_eq!(squash.source, replayed_fix);
    assert_eq!(squash.change_id, prior.change_id);
    assert_eq!(squash.requests, vec!["one", "fix1"]);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(zone_new.clone()));

    let fix2 = fx.commit(&zone_new, "fix2", "fix2\n", "fix2");
    fx.set_ref(ZONE_REF, &fix2);
    let replayed_fix2 = fx.commit(&replayed_fix, "fix2", "fix2\n", "fix2");
    let replayed_later2 = fx.commit(&replayed_fix2, "later", "later\n", "later");
    for (source, replayed) in [(&fix2, &replayed_fix2), (&replayed_later, &replayed_later2)] {
        join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
            result: ReplayResult::Clean(replayed.clone()), mapped: vec![MappedCommit { source: source.clone(), replayed: replayed.clone() }],
        }, settled: vec![] })));
    }
    let answer = fx.part(&log, &join, &fix("fix2"));
    assert_eq!(join.calls(), vec![
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&first).unwrap().tree) },
        JoinCall::ReplayMappedById { base: later.clone(), tip: fix1.clone(), onto: first.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: later.clone(), onto: replayed_fix.clone() },
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&replayed_fix).unwrap().tree) },
        JoinCall::ReplayMappedById { base: replayed_later.clone(), tip: fix2.clone(), onto: replayed_fix.clone() },
        JoinCall::ReplayMappedById { base: replayed_fix.clone(), tip: replayed_later.clone(), onto: replayed_fix2.clone() },
        JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.commit_info(&replayed_fix2).unwrap().tree) },
    ]);
    let SquashPartAnswer::Reordered { squash, zone_old, zone_new } = answer else { panic!("expected reorder: {answer:?}") };
    assert_eq!(zone_old, fix2);
    assert_eq!(zone_new, replayed_later2);
    assert_eq!(squash.source, replayed_fix2);
    assert_eq!(squash.change_id, prior.change_id);
    assert_eq!(squash.requests, vec!["one", "fix1", "fix2"]);
    assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(zone_new));
}
