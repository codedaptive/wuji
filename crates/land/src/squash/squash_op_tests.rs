// codechi:test rit
use super::squash_op;
use gitio::Oid;
use oplog::RefMove;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

#[test]
fn squash_op_records_the_key_kind_reason_and_move() {
    let new = oid('1');
    let rows = [
        (
            "land-squash",
            "refs/wuji/squash/land",
            None,
            "land-squash:refs/wuji/squash/land:none:1111111111111111111111111111111111111111:op-1",
            "squash moves refs/wuji/squash/land from nothing to 1111111111111111111111111111111111111111",
        ),
        (
            "land-squash",
            "refs/wuji/squash/land",
            Some(oid('a')),
            "land-squash:refs/wuji/squash/land:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:\
             1111111111111111111111111111111111111111:op-1",
            "squash moves refs/wuji/squash/land from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa to \
             1111111111111111111111111111111111111111",
        ),
        (
            "land-squash-request",
            "refs/wuji/request-squash/land/docs",
            None,
            "land-squash-request:refs/wuji/request-squash/land/docs:none:1111111111111111111111111111111111111111:op-1",
            "request squash moves refs/wuji/request-squash/land/docs from nothing to 1111111111111111111111111111111111111111",
        ),
        (
            "land-squash-request",
            "refs/wuji/request-squash/land/docs",
            Some(oid('a')),
            "land-squash-request:refs/wuji/request-squash/land/docs:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa:\
             1111111111111111111111111111111111111111:op-1",
            "request squash moves refs/wuji/request-squash/land/docs from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa to \
             1111111111111111111111111111111111111111",
        ),
    ];
    for (kind, refname, old, key, reason) in rows {
        let op = squash_op(kind, refname, old.as_ref(), &new, "op-1".into(), "actor", 42);
        assert_eq!(op.kind, kind, "{key}");
        assert_eq!(op.key, key);
        assert_eq!(op.reason, reason, "{key}");
        assert_eq!(op.moves, vec![RefMove { refname: refname.to_string(), old: old.clone(), new: new.clone() }]);
        assert_eq!((op.op_id.as_str(), op.actor.as_str(), op.at), ("op-1", "actor", 42));
    }
}
