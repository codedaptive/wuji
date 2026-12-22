// codechi:test rit
//! backup_op: every field as a literal, each push named as a move, and a key unique to each op id.

use super::backup_op;
use gitio::{Oid, PushLease, PushRef};
use oplog::{Op, RefMove};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

#[test]
fn names_the_host_in_its_key_and_reason_and_moves_nothing_for_no_pushes() {
    let op = backup_op("h1", "op-7".to_string(), "42@host", 1763030400, &[]).unwrap();
    assert_eq!(
        op,
        Op {
            op_id: "op-7".to_string(),
            key: "land-backup:h1:op-7".to_string(),
            kind: "land-backup".to_string(),
            actor: "42@host".to_string(),
            reason: "backup pushes in-flight refs to refs/wuji-backup/h1/ on the remote".to_string(),
            at: 1763030400,
            moves: vec![],
        }
    );
}

#[test]
fn each_push_is_a_move_in_push_order_old_from_the_lease_and_a_delete_new_the_null_id() {
    let rows = [
        (
            PushRef {
                refname: "refs/wuji-backup/h1/heads/zone/a".to_string(),
                new: Some(oid('a')),
                lease: PushLease::Absent,
            },
            RefMove { refname: "refs/wuji-backup/h1/heads/zone/a".to_string(), old: None, new: oid('a') },
        ),
        (
            PushRef {
                refname: "refs/wuji-backup/h1/heads/req/r".to_string(),
                new: Some(oid('b')),
                lease: PushLease::At(oid('c')),
            },
            RefMove { refname: "refs/wuji-backup/h1/heads/req/r".to_string(), old: Some(oid('c')), new: oid('b') },
        ),
        (
            PushRef {
                refname: "refs/wuji-backup/h1/wuji/snap/s".to_string(),
                new: None,
                lease: PushLease::At(oid('d')),
            },
            RefMove { refname: "refs/wuji-backup/h1/wuji/snap/s".to_string(), old: Some(oid('d')), new: oid('0') },
        ),
    ];
    for (push, expected) in &rows {
        let op = backup_op("h1", "op-1".to_string(), "1@a", 1, std::slice::from_ref(push)).unwrap();
        assert_eq!(op.moves, vec![expected.clone()], "{push:?}");
    }
    let pushes: Vec<PushRef> = rows.iter().map(|(push, _)| push.clone()).collect();
    let moves: Vec<RefMove> = rows.iter().map(|(_, expected)| expected.clone()).collect();
    assert_eq!(backup_op("h1", "op-1".to_string(), "1@a", 1, &pushes).unwrap().moves, moves);
}

#[test]
fn a_dotted_host_is_kept_whole() {
    let op = backup_op("box.local", "op-1".to_string(), "7@box", 5, &[]).unwrap();
    assert_eq!(op.key, "land-backup:box.local:op-1");
    assert_eq!(op.reason, "backup pushes in-flight refs to refs/wuji-backup/box.local/ on the remote");
}

#[test]
fn calls_differing_only_in_op_id_have_different_keys() {
    let first = backup_op("h1", "op-1".to_string(), "1@a", 10, &[]).unwrap();
    let second = backup_op("h1", "op-2".to_string(), "1@a", 10, &[]).unwrap();
    assert_ne!(first.key, second.key);
}
