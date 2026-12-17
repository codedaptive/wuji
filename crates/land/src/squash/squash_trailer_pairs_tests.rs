// codechi:test rit
use super::squash_trailer_pairs;
use gitio::Oid;
use oplog::ChangeId;

fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn squash_trailer_pairs_in_order() {
    let change_id = ChangeId::parse("zzzzyyyyxxxxwwwwvvvvuuuuttttssss").unwrap();
    let source = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let zone_rows = [
        ("Wuji-Change-Id", "zzzzyyyyxxxxwwwwvvvvuuuuttttssss"),
        ("Wuji-Zone", "land"),
        ("Wuji-Squash-Of", "2222222222222222222222222222222222222222"),
    ];
    let mut request_rows = zone_rows.to_vec();
    request_rows.push(("Wuji-Squash-Request", "docs"));
    let rows = [(None, pairs(&zone_rows)), (Some("docs"), pairs(&request_rows))];
    for (request, expected) in rows {
        assert_eq!(squash_trailer_pairs(&change_id, "land", &source, request), expected, "{request:?}");
    }
}
