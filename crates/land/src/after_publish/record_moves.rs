use wuji_types::RefMove;

pub(crate) fn record_moves(deletes: Vec<RefMove>, writes: Vec<RefMove>) -> Vec<RefMove> {
    let mut moves: Vec<RefMove> =
        deletes.into_iter().filter(|delete| !writes.iter().any(|write| write.refname == delete.refname)).collect();
    moves.extend(writes);
    moves
}
