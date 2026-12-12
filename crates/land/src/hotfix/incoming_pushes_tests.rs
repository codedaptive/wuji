// codechi:test zut
use super::incoming_pushes;
use gitio::{Oid, PushLease, PushRef};

#[test]
fn incoming_pushes_rows() {
    let h = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let a = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let b = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    let commit = PushRef {
        refname: "refs/wuji/incoming/1111111111111111111111111111111111111111/commit".into(),
        new: Some(h.clone()),
        lease: PushLease::Absent,
    };
    let evidence = vec![
        (format!("refs/wuji/evidence/{h}/test"), a.clone()),
        (format!("refs/wuji/evidence/{a}/other"), b.clone()),
        (format!("refs/wuji/evidence/{h}/review"), b.clone()),
    ];
    let test = PushRef {
        refname: "refs/wuji/incoming/1111111111111111111111111111111111111111/evidence/test".into(),
        new: Some(a),
        lease: PushLease::Absent,
    };
    let review = PushRef {
        refname: "refs/wuji/incoming/1111111111111111111111111111111111111111/evidence/review".into(),
        new: Some(b),
        lease: PushLease::Absent,
    };
    for (input, expected) in [(vec![], vec![commit.clone()]), (evidence, vec![commit, test, review])] {
        assert_eq!(incoming_pushes(&h, &input), expected, "{input:?}");
    }
}
