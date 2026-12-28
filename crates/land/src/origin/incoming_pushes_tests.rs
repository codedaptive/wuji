// codechi:test zut
use super::incoming_pushes;
use wuji_types::{Oid, PushLease, PushRef};

#[test]
fn incoming_pushes_rows() {
    let new = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    assert_eq!(
        incoming_pushes(&new),
        vec![PushRef {
            refname: "refs/wuji/incoming/1111111111111111111111111111111111111111/commit".into(),
            new: Some(new),
            lease: PushLease::Absent,
        }]
    );
}
