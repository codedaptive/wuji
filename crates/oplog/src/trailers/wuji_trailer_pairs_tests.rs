// codechi:test zut
use super::{wuji_trailer_pairs, WujiTrailers};
use crate::change_id::ChangeId;

#[test]
fn all_three_in_order() {
    let id = "kzlymxnwovpuqtrssrtqupvowxnymlzk";
    let full = WujiTrailers {
        change_id: Some(ChangeId::parse(id).unwrap()),
        request: Some("r1".into()),
        zone: Some("oplog".into()),
    };
    let change = ("Wuji-Change-Id", id);
    let request = ("Wuji-Request", "r1");
    let zone = ("Wuji-Zone", "oplog");
    for (fields, expected) in [
        (full.clone(), vec![change, request, zone]),
        (WujiTrailers { change_id: None, ..full.clone() }, vec![request, zone]),
        (WujiTrailers { request: None, ..full.clone() }, vec![change, zone]),
        (WujiTrailers { zone: None, ..full }, vec![change, request]),
        (WujiTrailers::default(), vec![]),
    ] {
        let pairs = wuji_trailer_pairs(&fields);
        assert_eq!(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(), expected, "{fields:?}");
    }
}
