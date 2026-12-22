// codechi:test rit
//! decide_remote_stand: the four judgements as rows, with literal ids.

use super::{decide_remote_stand, RemoteStand};
use gitio::Oid;

const FOUND: &str = "3333333333333333333333333333333333333333";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn decide_remote_stand_rows() {
    let rows = [
        ("absent", None, false, false, Some(RemoteStand::Behind { found: None })),
        ("contains expected", Some(oid(FOUND)), true, false, None),
        ("behind expected", Some(oid(FOUND)), false, true, Some(RemoteStand::Behind { found: Some(oid(FOUND)) })),
        ("diverged", Some(oid(FOUND)), false, false, Some(RemoteStand::Diverged { found: oid(FOUND) })),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(name, found, contains, behind, answer)| {
            let actual = decide_remote_stand(found, contains, behind);
            (actual != answer).then(|| format!("{name}: expected {answer:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
