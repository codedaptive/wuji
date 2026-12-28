// codechi:test zut
use super::{decide_hotfix, HotfixStep};
use wuji_types::Oid;

#[test]
fn decide_hotfix_rows() {
    let origin = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let hotfix = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let other = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    for (case, tip, parents, expected) in [
        ("repeat", &hotfix, vec![origin.clone()], HotfixStep::Repeat),
        ("other parent", &origin, vec![other.clone()], HotfixStep::NotOnOrigin),
        ("merge onto origin", &origin, vec![origin.clone(), other], HotfixStep::NotOnOrigin),
        ("single origin parent", &origin, vec![origin.clone()], HotfixStep::Publish),
    ] {
        assert_eq!(decide_hotfix(tip, &hotfix, &parents), expected, "{case}");
    }
}
