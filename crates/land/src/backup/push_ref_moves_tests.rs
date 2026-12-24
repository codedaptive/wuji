// codechi:test zut
use super::push_ref_moves;
use wuji_types::{Oid, PushLease, PushRef};
use wuji_types::RefMove;

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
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
        let moves = push_ref_moves(std::slice::from_ref(push)).unwrap();
        assert_eq!(moves, vec![expected.clone()], "{push:?}");
    }
    let pushes: Vec<PushRef> = rows.iter().map(|(push, _)| push.clone()).collect();
    let moves: Vec<RefMove> = rows.iter().map(|(_, expected)| expected.clone()).collect();
    assert_eq!(push_ref_moves(&pushes).unwrap(), moves);
}
