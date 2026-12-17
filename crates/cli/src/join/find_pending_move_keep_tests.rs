// codechi:test rit
//! find_pending_move on a "folder-keep" op: the last mover of the request ref, with the branch at its new tip and a
//! move deleting attempt branch k from that tip, is the keep's pending move (cause Keep { attempt: k }, no tree). A
//! keep that leaves the request ref where it was ends the search, an older op unread; a later save, a branch
//! elsewhere, a keep deleting no attempt branch from its new tip, and an undo of a keep are none.

use gitio::Oid;
use oplog::{OpPhase, OpRecord, RefMove, ValuedRecord};

use super::{find_pending_move, MoveCause, PendingMove};

const REQUEST: &str = "refs/heads/req/core/task";
const TRY_1: &str = "refs/heads/try/core/task/1";
const TRY_2: &str = "refs/heads/try/core/task/2";
const OLD: &str = "1111111111111111111111111111111111111111";
const KEPT: &str = "2222222222222222222222222222222222222222";
const LATER: &str = "3333333333333333333333333333333333333333";
const OTHER: &str = "4444444444444444444444444444444444444444";
const ZERO: &str = "0000000000000000000000000000000000000000";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn one(refname: &str, old: &str, new: &str) -> RefMove {
    RefMove { refname: refname.to_string(), old: Some(oid(old)), new: oid(new) }
}

fn done(op_id: &str, kind: &str, reason: &str, moves: Vec<RefMove>) -> ValuedRecord {
    ValuedRecord {
        record: OpRecord {
            op_id: op_id.to_string(),
            key: format!("{kind}:{op_id}"),
            kind: kind.to_string(),
            actor: "agent-a".to_string(),
            reason: reason.to_string(),
            at: 1_700_000_000,
            phase: OpPhase::Done,
            moves,
            result: None,
        },
        values: Vec::new(),
    }
}

/// A folder-keep op `op-keep`: the request moves from `from` to `to`, then try/1 is deleted from OTHER and try/2
/// from `to`.
fn keep(from: &str, to: &str) -> ValuedRecord {
    let moves = vec![one(REQUEST, from, to), one(TRY_1, OTHER, ZERO), one(TRY_2, to, ZERO)];
    done("op-keep", "folder-keep", "keep 2222222222222222222222222222222222222222 on refs/heads/req/core/task", moves)
}

#[test]
fn a_folder_keep_as_last_mover_is_its_pending_move() {
    let kept = PendingMove {
        request_ref: REQUEST.to_string(),
        old: oid(OLD),
        new: oid(KEPT),
        op_id: "op-keep".to_string(),
        folder_tree: None,
        cause: MoveCause::Keep { attempt: 2 },
    };
    let rebase = done("op-rebase", "join-rebase", "test", vec![one(REQUEST, OLD, KEPT)]);
    let save = done("op-save", "save", "test", vec![one(REQUEST, KEPT, LATER)]);
    let no_try = done("op-keep", "folder-keep", "keep", vec![one(REQUEST, OLD, KEPT), one(TRY_1, OTHER, ZERO)]);
    let undo = done("op-undo", "undo", "undo of folder-keep op op-keep", vec![one(REQUEST, KEPT, OLD)]);
    let rows: Vec<(&str, Vec<ValuedRecord>, &str, Option<PendingMove>)> = vec![
        ("a keep with the branch at its kept tip", vec![keep(OLD, KEPT)], KEPT, Some(kept)),
        ("a keep with the branch elsewhere", vec![keep(OLD, KEPT)], LATER, None),
        ("a keep leaving the ref where it was ends the search", vec![rebase, keep(KEPT, KEPT)], KEPT, None),
        ("a save after the keep", vec![keep(OLD, KEPT), save], LATER, None),
        ("a keep deleting no attempt branch from its kept tip", vec![no_try], KEPT, None),
        ("an undo of a keep", vec![keep(OLD, KEPT), undo], OLD, None),
    ];
    for (case, records, branch_at, expected) in rows {
        assert_eq!(find_pending_move(&records, REQUEST, Some(&oid(branch_at))), expected, "{case}");
    }
}
