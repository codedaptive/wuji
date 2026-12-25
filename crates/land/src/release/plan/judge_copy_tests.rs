use wuji_types::Oid;

use super::{judge_copy, CopyVerdict, Relation};

#[test]
fn judge_copy_names_each_copy_state() {
    let found = Oid::parse(&"e".repeat(40)).unwrap();
    let rows = [
        ("absent is made", None, Relation::Same, true, Some(CopyVerdict::Create)),
        ("absent is made even when the record lacks it", None, Relation::Diverged, false, Some(CopyVerdict::Create)),
        ("at the reference is present", Some(&found), Relation::Same, false, Some(CopyVerdict::Present)),
        ("ahead of the reference is present", Some(&found), Relation::Ahead, true, Some(CopyVerdict::Present)),
        ("behind the reference is stale", Some(&found), Relation::Behind, false, Some(CopyVerdict::Stale)),
        ("diverged with the record holding is divergent", Some(&found), Relation::Diverged, true, Some(CopyVerdict::Divergent)),
        ("diverged with no record holding is a conflict", Some(&found), Relation::Diverged, false, None),
        ("unknown ancestry is unknown", Some(&found), Relation::Unknown, false, Some(CopyVerdict::Unknown)),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(_, found, relation, holds, want)| judge_copy(*found, *relation, *holds) != *want)
        .map(|(name, ..)| name.to_string())
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
