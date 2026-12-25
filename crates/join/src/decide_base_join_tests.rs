use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::decide_base_join::decide_base_join;
use crate::partner::Partner;
use wuji_types::Oid;

const ZONE: &str = "1111111111111111111111111111111111111111";
const OLD_ZONE: &str = "2222222222222222222222222222222222222222";
const BASE: &str = "3333333333333333333333333333333333333333";
const P1: &str = "4444444444444444444444444444444444444444";
const P2: &str = "5555555555555555555555555555555555555555";
const NEW_P2: &str = "6666666666666666666666666666666666666666";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn partner(zone: &str, request: Option<&str>, tip: &str) -> Partner {
    Partner { zone: zone.into(), request: request.map(String::from), tip: oid(tip) }
}

fn read(request_in_zone: bool, base_parents: &[&str], recorded: &[Partner], current: &[Partner]) -> BaseJoinRead {
    BaseJoinRead {
        zone_tip: oid(ZONE),
        request_in_zone,
        base: oid(BASE),
        base_parents: base_parents.iter().map(|hex| oid(hex)).collect(),
        recorded: recorded.to_vec(),
        current: current.to_vec(),
    }
}

fn replay_onto_zone() -> BaseJoinDecision {
    BaseJoinDecision::ReplayOntoZone {
        base: oid("3333333333333333333333333333333333333333"),
        onto: oid("1111111111111111111111111111111111111111"),
    }
}

#[test]
fn decides_each_rule_in_order() {
    let one = [partner("p1", None, P1)];
    let two = [partner("p1", None, P1), partner("p2", None, P2)];
    let moved = [partner("p1", None, P1), partner("p2", None, NEW_P2)];
    let swapped = [partner("p2", None, P2), partner("p1", None, P1)];
    let swapped_moved = [partner("p2", None, NEW_P2), partner("p1", None, P1)];
    let three = [partner("p1", None, P1), partner("p2", None, P2), partner("p3", None, NEW_P2)];
    let recorded_duplicates = [partner("p1", None, P1), partner("p2", None, P2), partner("p2", None, P2)];
    let current_duplicates = [partner("p1", None, P1), partner("p1", None, P1), partner("p2", None, P2)];
    let request_a = [partner("p1", Some("a"), P1)];
    let request_b = [partner("p1", Some("b"), P1)];
    let rows = [
        ("in zone, base unchanged", read(true, &[ZONE, P1], &one, &one), BaseJoinDecision::Joined),
        ("in zone, zone moved", read(true, &[OLD_ZONE, P1], &one, &one), BaseJoinDecision::Joined),
        ("unchanged, one partner", read(false, &[ZONE, P1], &one, &one), replay_onto_zone()),
        ("unchanged, two partners", read(false, &[ZONE, P1, P2], &two, &two), replay_onto_zone()),
        ("unchanged, request partner", read(false, &[ZONE, P1], &request_a, &request_a), replay_onto_zone()),
        ("zone moved", read(false, &[OLD_ZONE, P1], &one, &one), BaseJoinDecision::Remerge),
        ("one partner moved", read(false, &[ZONE, P1, P2], &two, &moved), BaseJoinDecision::Remerge),
        ("reordered, unchanged", read(false, &[ZONE, P2, P1], &swapped, &two), replay_onto_zone()),
        ("reordered, one partner moved", read(false, &[ZONE, P1, P2], &two, &swapped_moved), BaseJoinDecision::Remerge),
        ("partner added to two-partner record", read(false, &[ZONE, P1, P2], &two, &three), BaseJoinDecision::Remerge),
        ("duplicate counts differ", read(false, &[ZONE, P1, P2, P2], &recorded_duplicates, &current_duplicates), BaseJoinDecision::Remerge),
        ("parents in caller order", read(false, &[ZONE, P2, P1], &two, &swapped), BaseJoinDecision::Remerge),
        ("base with a single parent", read(false, &[ZONE], &one, &one), BaseJoinDecision::Remerge),
        ("request partner's request differs", read(false, &[ZONE, P1], &request_a, &request_b), BaseJoinDecision::Remerge),
        ("recorded partner dropped", read(false, &[ZONE, P1, P2], &two, &one), BaseJoinDecision::Remerge),
        ("partner added to a plain record", read(false, &[ZONE, P1], &[], &one), BaseJoinDecision::Remerge),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, read, expected)| {
            let got = decide_base_join(&read);
            (got != expected).then(|| format!("{name}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
