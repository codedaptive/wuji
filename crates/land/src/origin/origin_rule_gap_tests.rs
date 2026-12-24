// codechi:test zut
use super::origin_rule_gap;
use crate::evidence::{EvidenceEntry, EvidenceRecord, EvidenceRule, HotfixRule};
use wuji_types::Oid;

#[test]
fn origin_rule_gap_rows() {
    let publish = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    let several = EvidenceRule { land: vec![], publish: vec!["a".into(), "b|c".into()] };
    let fix = HotfixRule { names: vec!["fix".into()] };
    let empty = HotfixRule { names: vec![] };
    let record = |name: &str| {
        EvidenceEntry::Record(EvidenceRecord {
            name: name.into(),
            commit: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
            tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
            actor: "me".into(),
            time: "2026-01-01T00:00:00Z".into(),
            detail: String::new(),
            file: None,
        })
    };
    let unreadable = EvidenceEntry::Unreadable {
        name: "publish-proof".into(),
        refname: "refs/wuji/evidence/1111111111111111111111111111111111111111/publish-proof".into(),
        why: "missing object".into(),
    };
    let missing = Some("the origin's rule lacks publish-proof");
    for (case, rule, hotfix, entries, expected) in [
        ("no rule", None, Some(&empty), vec![], Some("the origin has no evidence rule")),
        ("publish", Some(&publish), Some(&fix), vec![record("publish-proof")], None),
        ("hotfix", Some(&publish), Some(&fix), vec![record("fix")], None),
        ("neither", Some(&publish), Some(&fix), vec![], missing),
        ("alternatives", Some(&several), None, vec![], Some("the origin's rule lacks a; one of b, c")),
        ("empty hotfix", Some(&publish), Some(&empty), vec![], None),
        ("unreadable", Some(&publish), None, vec![unreadable], missing),
    ] {
        assert_eq!(origin_rule_gap(rule, hotfix, &entries).as_deref(), expected, "{case}");
    }
}
