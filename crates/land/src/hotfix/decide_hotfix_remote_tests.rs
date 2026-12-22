// codechi:test rit
//! decide_hotfix_remote: SPEC-land 11 "Step 1" as rows, with literal ids: landed, the remote at O (with and without
//! catch_up), a remote containing O, behind and absent (with and without catch_up), and diverged.

use super::{decide_hotfix_remote, HotfixRemote};
use crate::landing::RemoteStand;
use gitio::Oid;

const O: &str = "1111111111111111111111111111111111111111";
const H: &str = "2222222222222222222222222222222222222222";
const F: &str = "3333333333333333333333333333333333333333";
const B: &str = "4444444444444444444444444444444444444444";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn behind(found: Option<&str>) -> Option<RemoteStand> {
    Some(RemoteStand::Behind { found: found.map(oid) })
}

#[test]
fn decide_hotfix_remote_rows() {
    use HotfixRemote::{Landed, Push, Stood, TakeIn};
    use RemoteStand::{Behind, Diverged};
    let diverged = || Some(Diverged { found: oid(F) });
    // (case, landed, remote, stand, catch_up, expected)
    let rows = [
        ("landed", true, Some(H), None, false, Landed),
        ("landed with catch_up", true, Some(H), None, true, Landed),
        ("at origin", false, Some(O), None, false, Push { lease: Some(oid(O)) }),
        ("at origin with catch_up", false, Some(O), None, true, Push { lease: Some(oid(O)) }),
        ("contains origin", false, Some(F), None, false, TakeIn),
        ("contains origin with catch_up", false, Some(F), None, true, TakeIn),
        ("behind", false, Some(B), behind(Some(B)), false, Stood(Behind { found: Some(oid(B)) })),
        ("behind with catch_up", false, Some(B), behind(Some(B)), true, Push { lease: Some(oid(B)) }),
        ("absent", false, None, behind(None), false, Stood(Behind { found: None })),
        ("absent with catch_up", false, None, behind(None), true, Push { lease: None }),
        ("diverged", false, Some(F), diverged(), false, Stood(Diverged { found: oid(F) })),
        ("diverged with catch_up", false, Some(F), diverged(), true, Stood(Diverged { found: oid(F) })),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(case, landed, remote, stand, catch_up, expected)| {
            let remote = remote.map(oid);
            let actual = decide_hotfix_remote(landed, remote.as_ref(), &oid(O), stand.as_ref(), catch_up);
            (actual != expected).then(|| format!("{case}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
