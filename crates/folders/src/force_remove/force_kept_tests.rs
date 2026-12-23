use wuji_types::Oid;

use super::force_kept;

#[test]
fn force_kept_keeps_the_branch_tip_and_the_snapshot_whenever_there_are_any() {
    let tip = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let snap = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let branch = ("refs/wuji/dropped/red/one/op/branch".to_string(), tip.clone());
    let snapshot = ("refs/wuji/dropped/red/one/op/snapshot".to_string(), snap.clone());
    let zone = ("refs/wuji/dropped/zone/red/op/branch".to_string(), tip.clone());
    let request = Some("one");
    for (case, name, tips, expected) in [
        ("zone with tip", None, (Some(&tip), None), vec![zone]),
        ("zone without tip", None, (None, None), vec![]),
        ("request tip and snapshot", request, (Some(&tip), Some(&snap)), vec![branch.clone(), snapshot.clone()]),
        ("request tip only", request, (Some(&tip), None), vec![branch]),
        ("request snapshot only", request, (None, Some(&snap)), vec![snapshot]),
        ("request neither", request, (None, None), vec![]),
    ] {
        assert_eq!(force_kept("red", name, "op", tips).unwrap(), expected, "{case}");
    }
}
