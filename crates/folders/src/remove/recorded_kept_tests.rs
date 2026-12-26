// codechi:test zut

use wuji_types::{ContentOn, FolderError, Kept, Oid, RefMove};

use super::recorded_kept;

#[test]
fn recorded_kept_finds_only_the_created_ref() {
    let tip = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let delete = |name: &str| RefMove {
        refname: name.to_string(),
        old: Some(tip.clone()),
        new: Oid::parse("0000000000000000000000000000000000000000").unwrap(),
    };
    let branch = delete("refs/heads/req/a/b");
    let snap = delete("refs/wuji/snap/a/b");
    let name = "refs/wuji/dropped/a/b/op-4/branch";
    let create = RefMove { refname: name.to_string(), old: None, new: tip };
    let zone = ("kept.on".to_string(), "zone".to_string());
    let origin = ("kept.on".to_string(), "origin".to_string());
    let folder = ("folder.1".to_string(), "request".to_string());
    let kept = |on| Some(Kept { ref_name: name.to_string(), on });
    for (case, moves, values, expected) in [
        ("legacy", vec![create.clone(), branch.clone(), snap.clone()], vec![folder.clone()], kept(ContentOn::Zone)),
        ("zone", vec![create.clone()], vec![zone.clone()], kept(ContentOn::Zone)),
        ("parent", vec![create.clone()], vec![("kept.on".to_string(), "parent".to_string())], kept(ContentOn::Parent)),
        ("origin first", vec![branch.clone(), create.clone()], vec![folder, origin.clone(), zone], kept(ContentOn::Origin)),
        ("branch alone", vec![branch.clone()], vec![], None),
        ("only deletes", vec![branch, snap], vec![origin], None),
    ] {
        assert_eq!(recorded_kept("op-4", &moves, &values).unwrap(), expected, "{case}");
    }
    let unknown = [("kept.on".to_string(), "other".to_string())];
    assert!(matches!(
        recorded_kept("op-91", &[create], &unknown),
        Err(FolderError::Oplog(wuji_types::OplogError::Malformed { line: None, reason })) if reason.contains("op-91") && reason.contains("parent")
    ));
}
