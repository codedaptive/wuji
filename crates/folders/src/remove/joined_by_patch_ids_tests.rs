use wuji_types::PatchId;

use super::joined_by_patch_ids::joined_by_patch_ids;

#[test]
fn matches_every_nonempty_request_change() {
    let a = Some(PatchId::parse(&"a".repeat(40)).unwrap());
    let b = Some(PatchId::parse(&"b".repeat(40)).unwrap());
    for (request, zone, expected) in [
        (vec![], vec![a.clone()], false),
        (vec![None], vec![None, a.clone()], false),
        (vec![a.clone()], vec![], false),
        (vec![a.clone(), b.clone()], vec![None, a.clone()], false),
        (vec![None, a.clone()], vec![b.clone(), a.clone()], true),
        (vec![a.clone(), a.clone()], vec![a.clone()], true),
        (vec![a.clone(), b.clone()], vec![b, None, a], true),
    ] {
        assert_eq!(joined_by_patch_ids(&request, &zone), expected, "{request:?} against {zone:?}");
    }
}
