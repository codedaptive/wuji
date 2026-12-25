use wuji_types::Oid;

use super::force_kept;
use crate::plan::KeptOwner;

#[test]
fn force_kept_keeps_the_branch_tip_and_the_snapshot_whenever_there_are_any() {
    let tip = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let snap = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let branch = ("refs/wuji/dropped/red/one/op/branch".to_string(), tip.clone());
    let snapshot = ("refs/wuji/dropped/red/one/op/snapshot".to_string(), snap.clone());
    let zone = ("refs/wuji/dropped/zone/red/op/branch".to_string(), tip.clone());
    let checkout_branch = ("refs/wuji/kept/fix-a/op/branch".to_string(), tip.clone());
    let checkout_snapshot = ("refs/wuji/kept/fix-a/op/snapshot".to_string(), snap.clone());
    let red = KeptOwner::Zone { zone: "red".to_string() };
    let request = KeptOwner::Request { zone: "red".to_string(), request: "one".to_string() };
    let checkout = KeptOwner::Checkout { branch: "refs/heads/fix-a".to_string() };
    for (case, owner, tips, expected) in [
        ("zone with tip", &red, (Some(&tip), None), vec![zone]),
        ("zone without tip", &red, (None, None), vec![]),
        ("request tip and snapshot", &request, (Some(&tip), Some(&snap)), vec![branch.clone(), snapshot.clone()]),
        ("request tip only", &request, (Some(&tip), None), vec![branch]),
        ("request snapshot only", &request, (None, Some(&snap)), vec![snapshot]),
        ("request neither", &request, (None, None), vec![]),
        (
            "checkout tip and snapshot",
            &checkout,
            (Some(&tip), Some(&snap)),
            vec![checkout_branch, checkout_snapshot],
        ),
        ("checkout neither", &checkout, (None, None), vec![]),
    ] {
        assert_eq!(force_kept(owner, "op", tips).unwrap(), expected, "{case}");
    }
}
