use wuji_types::{Oid, Op, RefMove};

use super::{release_op, RecordStep};
use crate::release::policy::LineVersion;

#[test]
fn release_op_keys_each_record_of_the_run() {
    let create = RefMove {
        refname: "refs/heads/develop-1.3.x".to_string(),
        old: None,
        new: Oid::parse(&"a".repeat(40)).unwrap(),
    };
    let version = LineVersion { major: 1, minor: 3 };
    let rows = [
        ("write record", 1, Some(&version), RecordStep::Write, vec![create.clone()],
         "add-release/op-7/1", "add-release 1.3 write"),
        ("end record with no version", 2, None, RecordStep::End, vec![], "add-release/op-7/2", "add-release - end"),
    ];
    for (name, seq, version, step, moves, key, reason) in rows {
        let want = Op {
            op_id: "op-7".to_string(),
            key: key.to_string(),
            kind: "add-release".to_string(),
            actor: "bob".to_string(),
            reason: reason.to_string(),
            at: 1700,
            moves: moves.clone(),
        };
        assert_eq!(release_op("op-7", seq, "bob", 1700, version, step, moves), want, "{name}");
    }
}
