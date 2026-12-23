use wuji_types::Oid;

use super::force_kept;

#[test]
fn force_kept_preserves_each_existing_tip_and_distinct_work() {
    let tip = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let snap = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    let branch = ("refs/wuji/dropped/red/one/op/branch".to_string(), tip.clone());
    let snapshot = ("refs/wuji/dropped/red/one/op/snapshot".to_string(), snap.clone());
    let zone = ("refs/wuji/dropped/zone/red/op/branch".to_string(), tip.clone());
    let request = Some("one");
    let both = (Some(&tip), Some(&snap));
    let missing = (None, Some(&snap));
    for (case, name, present, saved, differs, tips, expected) in [
        ("zone", None, true, true, false, (Some(&tip), None), vec![zone]),
        ("saved", request, true, true, false, both, vec![branch.clone()]),
        ("unsaved", request, true, false, false, both, vec![branch.clone(), snapshot.clone()]),
        ("gone equal", request, false, false, false, both, vec![branch.clone()]),
        ("gone differs", request, false, true, true, both, vec![branch, snapshot.clone()]),
        ("only snapshot", request, true, false, false, missing, vec![snapshot.clone()]),
        ("gone without branch", request, false, true, false, missing, vec![snapshot]),
        ("saved without branch", request, true, true, false, missing, vec![]),
        ("no refs", request, true, false, false, (None, None), vec![]),
    ] {
        assert_eq!(force_kept("red", name, "op", present, saved, differs, tips).unwrap(), expected, "{case}");
    }
}
