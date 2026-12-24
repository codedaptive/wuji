// codechi:test zut
use super::held_entries;
use crate::evidence::{EvidenceEntry, EvidenceRecord};
use wuji_types::Oid;

#[test]
fn held_entries_rows() {
    let record = EvidenceEntry::Record(EvidenceRecord {
        name: "review".into(),
        commit: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        tree: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        actor: "reviewer".into(),
        time: "2026-01-01T00:00:00Z".into(),
        detail: String::new(),
        file: None,
    });
    let unreadable = |name: &str| EvidenceEntry::Unreadable {
        name: name.into(),
        refname: format!("refs/wuji/evidence/1111111111111111111111111111111111111111/{name}"),
        why: "missing object".into(),
    };
    for (case, origin, carried, expected) in [
        ("empty", vec![], vec![record.clone()], vec![record.clone()]),
        ("held", vec![record.clone()], vec![unreadable("review")], vec![record.clone()]),
        ("unreadable", vec![unreadable("review")], vec![record.clone()], vec![unreadable("review")]),
        ("order", vec![record.clone()], vec![unreadable("b"), unreadable("a")],
            vec![record, unreadable("b"), unreadable("a")]),
    ] {
        assert_eq!(held_entries(origin, carried), expected, "{case}");
    }
}
