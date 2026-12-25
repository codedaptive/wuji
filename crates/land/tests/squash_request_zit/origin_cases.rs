// codechi:test zit
use crate::fixture::*;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::GitObjects;

#[test]
fn squash_request_starts_after_origin() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let zone = fx.commit(&fx.base, &[("zone", "z\n")], "zone", "other");
    let origin = fx.commit(&fx.base, &[("develop", "d\n")], "develop", "other");
    let first = fx.commit(&origin, &[("own1", "c1\n")], "c1", REQUEST);
    let second = fx.commit(&first, &[("own2", "c2\n")], "c2", REQUEST);
    fx.set_ref("refs/heads/main", &origin);
    fx.set_ref(ZONE_REF, &zone);
    fx.set_ref(REQUEST_REF, &second);
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(origin.clone()))));
    answer_clean(&join, &first);
    answer_clean(&join, &second);
    let squash = made(fx.squash(&log, &join, &fx.base));
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: zone.clone(), origin_tip: Some(origin.clone()), request_tip: second.clone(), base: Some(fx.base.clone()) },
        JoinCall::ReplayMappedById { base: origin.clone(), tip: first.clone(), onto: origin.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: second.clone(), onto: first.clone() },
    ]);
    assert_eq!(squash.source, second);
    let info = fx.git.commit_info(&squash.commit).unwrap();
    assert_eq!(info.parents, vec![origin]);
    assert_eq!(info.message.lines().filter(|line| line.starts_with("- docs:")).collect::<Vec<_>>(), ["- docs: c1; c2"]);
    for path in ["base", "develop", "own1", "own2"] {
        assert!(fx.git.tree_entry(&info.tree, Path::new(path)).unwrap().is_some(), "{path}");
    }
    assert_eq!(fx.git.tree_entry(&info.tree, Path::new("zone")).unwrap(), None);
}

#[test]
fn squash_request_uses_record_base_when_zone_moved() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let zone = fx.commit(&fx.base, &[("zone", "z\n")], "zone", "other");
    let first = fx.commit(&zone, &[("first", "first\n")], "first work", REQUEST);
    let origin = fx.commit(&fx.base, &[("zone", "z\n"), ("first", "first\n")], "published", "other");
    let second = fx.commit(&first, &[("second", "second\n")], "second work", REQUEST);
    let replayed_first = fx.commit(&origin, &[], "first work", REQUEST);
    let replayed_second = fx.commit(&replayed_first, &[("second", "second\n")], "second work", REQUEST);
    fx.set_ref("refs/heads/main", &origin);
    fx.set_ref(ZONE_REF, &origin);
    fx.set_ref(REQUEST_REF, &second);
    join.set_answer(JoinMemoryAnswer::ReplayRangeStartWithOrigin(Ok(Some(zone.clone()))));
    answer_clean(&join, &replayed_first);
    answer_clean(&join, &replayed_second);
    let squash = made(fx.squash(&log, &join, &zone));
    assert_eq!(join.calls(), vec![
        JoinCall::ReplayRangeStartWithOrigin { zone_tip: origin.clone(), origin_tip: Some(origin.clone()), request_tip: second.clone(), base: Some(zone.clone()) },
        JoinCall::ReplayMappedById { base: zone.clone(), tip: first.clone(), onto: origin.clone() },
        JoinCall::ReplayMappedById { base: first.clone(), tip: second.clone(), onto: replayed_first.clone() },
    ]);
    assert_eq!(squash.source, second);
    let info = fx.git.commit_info(&squash.commit).unwrap();
    assert_eq!(info.parents, vec![origin]);
    assert_eq!(info.message.lines().filter(|line| line.starts_with("- docs:")).collect::<Vec<_>>(), ["- docs: first work; second work"]);
    for path in ["base", "zone", "first", "second"] {
        assert!(fx.git.tree_entry(&info.tree, Path::new(path)).unwrap().is_some(), "{path}");
    }
}
