// codechi:test zut
use super::pick_wuji_trailers;
use crate::change_id::{ChangeId, ChangeIdError};

const A: &str = "kzlymxnwovpuqtrssrtqupvowxnymlzk";
const B: &str = "zzzzzzzzzzzzzzzzkkkkkkkkkkkkkkkk";

#[test]
fn all_three_present_fill_each_field() {
    for (list, id, request, zone) in [
        (vec![], None, None, None),
        (vec![("Change-Id", "bad"), ("Signed-off-by", "A")], None, None, None),
        (vec![("Mortar-Change-Id", A), ("Mortar-Request", "r"), ("mortar-zone", "z")], Some(A), Some("r"), Some("z")),
        (vec![("wuji-change-id", A), ("WUJI-CHANGE-ID", B), ("Mortar-Change-Id", "bad")], Some(B), None, None),
        (vec![("Wuji-Request", "a"), ("WUJI-REQUEST", "b"), ("Mortar-Request", "c"), ("Mortar-Zone", "z")], None, Some("b"), Some("z")),
        (vec![("Wuji-Zone", "a"), ("wuji-zone", "b"), ("Mortar-Zone", "c")], None, None, Some("b")),
        (vec![("Wuji-Change-Id", A), ("Wuji-Request", "r"), ("Wuji-Zone", "z"), ("Mortar-Change-Id", B)], Some(A), Some("r"), Some("z")),
    ] {
        let pairs: Vec<_> = list.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
        let actual = pick_wuji_trailers(&pairs).unwrap();
        assert_eq!((actual.change_id.as_ref().map(ChangeId::as_str), actual.request.as_deref(), actual.zone.as_deref()),
            (id, request, zone), "{pairs:?}");
    }
}

#[test]
fn malformed_then_valid_change_id_is_refused_naming_the_bad_one() {
    for key in ["Wuji-Change-Id", "Mortar-Change-Id"] {
        let pairs = [(key.into(), "bad".into()), (key.into(), A.into())];
        for input in [&pairs[..1], &pairs[..]] {
            assert!(matches!(pick_wuji_trailers(input), Err(ChangeIdError::Malformed { text, .. }) if text == "bad"), "{input:?}");
        }
    }
}
