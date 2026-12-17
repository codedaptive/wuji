// codechi:test zut
use super::request_squash_ref;

#[test]
fn request_squash_ref_names_zone_and_request_under_refs_wuji_request_squash() {
    assert_eq!(request_squash_ref("land", "WO-land-docs"), "refs/wuji/request-squash/land/WO-land-docs");
}
