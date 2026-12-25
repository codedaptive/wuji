// codechi:test zit
use crate::fixture::*;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{is_request_squash, squash_with_commit_hooks_settling};
use oplog_memory::LogMemory;
use std::path::{Path, PathBuf};
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{MappedReplay, MergeTreeOutcome, Receipts, ReplayResult, Settled, SquashAnswer, SquashRequestAnswer};

#[test]
fn squash_request_selects_commits() {
    for case in ["unjoined", "joined"] {
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let request = fx.commit(&fx.base, &[("docs", "docs\n")], "docs work", REQUEST);
        let other = fx.commit(if case == "joined" { &request } else { &fx.base }, &[("other", "other\n")], "other work", "other");
        fx.set_ref(ZONE_REF, &other);
        fx.set_ref(REQUEST_REF, &request);
        let zone_squash = match squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &Receipts(&|_: &Path| false)).unwrap().answer {
            SquashAnswer::Made(squash) => squash,
            answer => panic!("expected zone squash: {answer:?}"),
        };
        join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(if case == "joined" { request.clone() } else { fx.base.clone() }))));
        answer_clean(&join, &request);
        let squash = made(fx.squash(&log, &join, &fx.base));
        assert_eq!(join.calls(), vec![
            JoinCall::SettleReceipts { onto: fx.base.clone(), outcome: MergeTreeOutcome::Clean(fx.git.tree_of(&other).unwrap()) },
            JoinCall::ReplayRangeStartWithOrigin { zone_tip: other.clone(), origin_tip: Some(fx.base.clone()), request_tip: request.clone(), base: Some(fx.base.clone()) },
            JoinCall::ReplayMappedById { base: fx.base.clone(), tip: request.clone(), onto: fx.base.clone() },
        ], "{case}");
        assert_eq!(squash.source, request, "{case}");
        assert_eq!(squash.requests, vec!["docs"], "{case}");
        assert_eq!(fx.git.read_ref(REQUEST_SQUASH_REF).unwrap(), Some(squash.commit.clone()), "{case}");
        assert_eq!(fx.git.read_ref(REQUEST_REF).unwrap(), Some(request.clone()), "{case}");
        assert_eq!(fx.git.read_ref(ZONE_REF).unwrap(), Some(other), "{case}");
        assert_eq!(fx.git.read_ref("refs/wuji/squash/land").unwrap(), Some(zone_squash.commit), "{case}");
        let info = fx.git.commit_info(&squash.commit).unwrap();
        assert_eq!(info.parents, vec![fx.base.clone()], "{case}");
        assert!(is_request_squash(&info.message), "{case}");
        let docs = fx.git.tree_entry(&info.tree, Path::new("docs")).unwrap().unwrap();
        assert_eq!(fx.git.object_bytes(&[docs]).unwrap(), vec![b"docs\n".to_vec()], "{case}");
        assert_eq!(fx.git.tree_entry(&info.tree, Path::new("other")).unwrap(), None, "{case}");
        assert_eq!(log.read_op_log().unwrap().records.last().unwrap().kind, "land-squash-request", "{case}");
    }
}

#[test]
fn squash_request_conflict_preserves_refs_and_log() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let zone = fx.commit(&fx.base, &[("base", "zone\n")], "zone work", "other");
    let request = fx.commit(&zone, &[("base", "request\n")], "docs work", REQUEST);
    fx.set_ref(ZONE_REF, &zone);
    fx.set_ref(REQUEST_REF, &request);
    let before = fx.git.list_refs("refs/").unwrap();
    let records = log.read_op_log().unwrap().records;
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(zone.clone()))));
    join.set_answer(JoinMemoryAnswer::ReplayMappedById(Ok(Settled { answer: MappedReplay {
        result: ReplayResult::Conflicted { commit: request.clone(), replayed_tip: fx.base.clone(), remaining: vec![],
            tree: fx.git.tree_of(&request).unwrap(), files: vec![PathBuf::from("base")] }, mapped: vec![],
    }, settled: vec![] })));
    assert_eq!(fx.squash(&log, &join, &zone), SquashRequestAnswer::ReplayConflicted { commit: request.clone(), files: vec![PathBuf::from("base")] });
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: zone.clone(), origin_tip: Some(fx.base.clone()), request_tip: request.clone(), base: Some(zone.clone()) },
        JoinCall::ReplayMappedById { base: zone.clone(), tip: request.clone(), onto: fx.base.clone() },
    ]);
    assert_eq!(fx.git.list_refs("refs/").unwrap(), before);
    assert_eq!(log.read_op_log().unwrap().records, records);
}

#[test]
fn squash_request_repeat_and_resquash() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let first = fx.commit(&fx.base, &[("docs", "one\n")], "first", REQUEST);
    fx.set_ref(REQUEST_REF, &first);
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(fx.base.clone()))));
    answer_clean(&join, &first);
    let old = made(fx.squash(&log, &join, &fx.base));
    let records = log.read_op_log().unwrap().records;
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(fx.base.clone()))));
    answer_clean(&join, &first);
    assert_eq!(fx.squash(&log, &join, &fx.base), SquashRequestAnswer::Squashed(SquashAnswer::Same(old.clone())));
    assert_eq!(log.read_op_log().unwrap().records, records);
    let second = fx.commit(&first, &[("docs", "two\n")], "second", REQUEST);
    fx.set_ref(REQUEST_REF, &second);
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(fx.base.clone()))));
    answer_clean(&join, &first);
    answer_clean(&join, &second);
    let new = made(fx.squash(&log, &join, &fx.base));
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: fx.base.clone(), origin_tip: Some(fx.base.clone()), request_tip: first.clone(), base: Some(fx.base.clone()) },
        JoinCall::ReplayMappedById { base: fx.base.clone(), tip: first.clone(), onto: fx.base.clone() },
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: fx.base.clone(), origin_tip: Some(fx.base.clone()), request_tip: first.clone(), base: Some(fx.base.clone()) },
        JoinCall::ReplayMappedById { base: fx.base.clone(), tip: first.clone(), onto: fx.base.clone() },
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: fx.base.clone(), origin_tip: Some(fx.base.clone()), request_tip: second.clone(), base: Some(fx.base.clone()) },
        JoinCall::ReplayMappedById { base: fx.base.clone(), tip: first.clone(), onto: fx.base.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: second.clone(), onto: first.clone() },
    ]);
    assert_eq!(new.change_id, old.change_id);
    assert_ne!(new.commit, old.commit);
    assert_eq!(new.source, second);
    assert_eq!(fx.git.read_ref(REQUEST_SQUASH_REF).unwrap(), Some(new.commit));
}
