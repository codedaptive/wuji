// codechi:test zit
use wuji_api::GitObjects;
use crate::fixture::repo;
use wuji_types::Oid;

#[test]
fn object_bytes_absent() {
    let r = repo();
    let id = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let error = r.git.object_bytes(&[id]).unwrap_err();
    assert_eq!(error.stderr, "cat-file: header \"1111111111111111111111111111111111111111 missing\"");
}
