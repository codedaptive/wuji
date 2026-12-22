use gitio::{GitError, Oid};
use oplog::{Op, RefMove};

use super::remove_key::remove_key;

pub(crate) fn remove_op(
    op_id: String,
    actor: String,
    at: u64,
    branch_ref: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    kept: &[(String, Oid)],
) -> Result<Op, GitError> {
    let zero = Oid::parse(&"0".repeat(tip.as_str().len()))?;
    let mut moves = Vec::with_capacity(kept.len() + 2);
    for (name, oid) in kept {
        moves.push(RefMove { refname: name.clone(), old: None, new: oid.clone() });
    }
    moves.push(RefMove {
        refname: branch_ref.to_string(),
        old: Some(tip.clone()),
        new: zero.clone(),
    });
    if let Some((refname, oid)) = snap {
        moves.push(RefMove {
            refname: refname.to_string(),
            old: Some(oid.clone()),
            new: zero,
        });
    }
    Ok(Op {
        op_id,
        key: remove_key(branch_ref, tip),
        kind: "folder-remove".to_string(),
        actor,
        reason: format!("remove folder branch {branch_ref}"),
        at,
        moves,
    })
}
