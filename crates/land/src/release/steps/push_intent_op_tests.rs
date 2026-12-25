use wuji_types::{Oid, Op, PushLease, PushRef, RefMove};

use super::{push_intent_op, ReleaseRun};
use crate::release::policy::LineVersion;

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

#[test]
fn push_intent_op_names_the_run_the_write_the_remote_and_each_sent_ref() {
    let develop = "refs/heads/develop-3.3.x".to_string();
    let candidate = "refs/heads/candidate-3.3.x".to_string();
    let create = PushRef { refname: develop.clone(), new: Some(id('a')), lease: PushLease::Absent };
    let guard = PushRef { refname: candidate.clone(), new: Some(id('b')), lease: PushLease::At(id('b')) };
    let made = RefMove { refname: develop, old: None, new: id('a') };
    let guarded = RefMove { refname: candidate, old: Some(id('b')), new: id('b') };
    let rows = [
        (1, "origin", vec![create.clone(), guard], "add-release/op-7/1/push/origin", vec![made.clone(), guarded]),
        (3, "backup", vec![create], "add-release/op-7/3/push/backup", vec![made]),
    ];
    for (records, remote, refs, key, moves) in rows {
        let run = ReleaseRun {
            op_id: "op-7".to_string(),
            actor: "frey".to_string(),
            records,
            version: Some(LineVersion { major: 3, minor: 3 }),
            ..ReleaseRun::default()
        };
        let want = Op {
            op_id: "op-7".to_string(),
            key: key.to_string(),
            kind: "add-release".to_string(),
            actor: "frey".to_string(),
            reason: format!("add-release 3.3 write, push to {remote}"),
            at: 1700,
            moves,
        };
        assert_eq!(push_intent_op(&run, remote, &refs, 1700), want, "{key}");
    }
}
