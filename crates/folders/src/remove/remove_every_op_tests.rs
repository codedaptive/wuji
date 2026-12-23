// codechi:test rit
//! The remove-every op's every field, from literals.

use std::path::Path;

use wuji_types::Op;

use super::remove_every_op::remove_every_op;

#[test]
fn journals_one_folder_with_no_moves_under_a_key_ending_in_its_op_id() {
    let op = remove_every_op("op-7".to_string(), "agent-a".to_string(), 1763030400, Path::new("/w/red/one"));
    assert_eq!(
        op,
        Op {
            op_id: "op-7".to_string(),
            key: "folders:remove-every:/w/red/one@op-7".to_string(),
            kind: "folder-remove".to_string(),
            actor: "agent-a".to_string(),
            reason: "remove folder /w/red/one".to_string(),
            at: 1763030400,
            moves: vec![],
        }
    );
}
