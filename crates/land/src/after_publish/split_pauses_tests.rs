// codechi:test zut
//! split_pauses: the moves in their order with their settled lists, and each present pause in the same order.

use super::{split_pauses, ZoneMove, ZoneReplayPause};
use wuji_types::Oid;
use wuji_types::Settled;
use std::path::PathBuf;

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const C: &str = "3333333333333333333333333333333333333333";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn current(zone: &str) -> ZoneMove {
    ZoneMove::Current { zone: zone.to_string(), tip: oid(A) }
}

fn conflicted(zone: &str) -> ZoneMove {
    ZoneMove::Conflicted { zone: zone.to_string(), tip: oid(A), commit: oid(B), files: vec![PathBuf::from("a.txt")] }
}

fn pause(zone: &str) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: zone.to_string(),
        tip: oid(A),
        origin: oid(C),
        commit: oid(B),
        replayed_tip: oid(C),
        tree: oid(C),
        files: vec![PathBuf::from("a.txt")],
        resolved: vec![],
        remaining: vec![],
        mapped: vec![],
        deletes: vec![],
        writes: vec![],
    }
}

fn settled<T>(answer: T, paths: &[&str]) -> Settled<T> {
    Settled { answer, settled: paths.iter().map(PathBuf::from).collect() }
}

#[test]
fn split_pauses_keeps_the_order_of_moves_and_of_pauses() {
    type Row = (&'static str, Vec<Settled<(ZoneMove, Option<ZoneReplayPause>)>>, Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>);
    let rows: Vec<Row> = vec![
        ("none", vec![], vec![], vec![]),
        (
            "no pause",
            vec![settled((current("x"), None), &["s.txt"])],
            vec![settled(current("x"), &["s.txt"])],
            vec![],
        ),
        (
            "pauses between moves",
            vec![
                settled((conflicted("p"), Some(pause("p"))), &["p.txt"]),
                settled((current("x"), None), &[]),
                settled((conflicted("q"), Some(pause("q"))), &[]),
            ],
            vec![settled(conflicted("p"), &["p.txt"]), settled(current("x"), &[]), settled(conflicted("q"), &[])],
            vec![pause("p"), pause("q")],
        ),
    ];
    for (name, moves, expected_moves, expected_pauses) in rows {
        assert_eq!(split_pauses(moves), (expected_moves, expected_pauses), "{name}");
    }
}
