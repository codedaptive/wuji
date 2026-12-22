// codechi:test zut
use crate::{RecoveryDecision, RefMove};
use wuji_types::Oid;

#[test]
fn decide_recovery() {
    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let movement = |name: &str, old: Option<&Oid>, new: &Oid, actual: Option<&Oid>| {
        (RefMove { refname: name.into(), old: old.cloned(), new: new.clone() }, actual.cloned())
    };
    let update = movement("refs/a", Some(&a), &b, Some(&b));
    let unchanged = movement("refs/b", Some(&a), &a, Some(&b));
    let absent = movement("refs/c", None, &zero, None);
    let foreign = movement("refs/d", None, &b, Some(&a));
    let deleted = movement("refs/e", Some(&a), &zero, None);
    let failed = vec![foreign.clone(), absent, movement("refs/f", None, &a, None)];
    let mixed = vec![update.clone(), unchanged.clone(), foreign];
    for (refs, expected) in [
        (vec![], RecoveryDecision::Done),
        (vec![unchanged.clone()], RecoveryDecision::Done),
        (vec![update, unchanged, deleted, movement("refs/g", None, &a, Some(&a))], RecoveryDecision::Done),
        (failed.clone(), RecoveryDecision::Failed(failed)),
        (mixed.clone(), RecoveryDecision::Mixed(mixed)),
    ] {
        assert_eq!(super::decide_recovery(&refs), expected, "{refs:?}");
    }
}
