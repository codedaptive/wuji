// codechi:test zut
use crate::{Oid, ZoneMove, ZoneReplayPause, ZoneResolved};

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn pause(tip: &str) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: "zone/join".to_string(),
        tip: oid(tip),
        origin: oid("5555555555555555555555555555555555555555"),
        commit: oid("6666666666666666666666666666666666666666"),
        replayed_tip: oid("7777777777777777777777777777777777777777"),
        tree: oid("8888888888888888888888888888888888888888"),
        files: vec![],
        resolved: vec![],
        remaining: vec![],
        mapped: vec![],
        deletes: vec![],
        writes: vec![],
    }
}

fn moved(not_replayed: &[&str]) -> ZoneResolved {
    ZoneResolved::Moved {
        zone_move: ZoneMove::Current { zone: "zone/join".to_string(), tip: oid("1111111111111111111111111111111111111111") },
        folder_tree: oid("2222222222222222222222222222222222222222"),
        not_replayed: not_replayed.iter().map(|hex| oid(hex)).collect(),
    }
}

fn paused(tip: &str, not_replayed: &[&str]) -> ZoneResolved {
    ZoneResolved::Paused { pause: pause(tip), not_replayed: not_replayed.iter().map(|hex| oid(hex)).collect() }
}

#[test]
fn zone_resolved_moved_and_paused_compare_by_not_replayed() {
    let t1 = "1111111111111111111111111111111111111111";
    let t2 = "2222222222222222222222222222222222222222";
    let c = "3333333333333333333333333333333333333333";
    let d = "4444444444444444444444444444444444444444";
    for (case, left, right, equal) in [
        ("moved, same not_replayed", moved(&[c]), moved(&[c]), true),
        ("moved, not_replayed differs only", moved(&[c]), moved(&[d]), false),
        ("moved, not_replayed empty against one id", moved(&[]), moved(&[c]), false),
        ("paused, same pause and not_replayed", paused(t1, &[c]), paused(t1, &[c]), true),
        ("paused, not_replayed differs only", paused(t1, &[c]), paused(t1, &[d]), false),
        ("paused, not_replayed order differs only", paused(t1, &[c, d]), paused(t1, &[d, c]), false),
        ("paused, pause differs only", paused(t1, &[c]), paused(t2, &[c]), false),
        ("paused against moved, same not_replayed", paused(t1, &[c]), moved(&[c]), false),
    ] {
        assert_eq!(left == right, equal, "{case}");
    }
}
