use gitio::{GitError, Oid};
use oplog::{Op, RefMove};

pub(super) fn force_op(
    op_id: String,
    actor: &str,
    at: u64,
    missing_branch: &str,
    snap: Option<(&str, &Oid)>,
    kept: &[(String, Oid)],
) -> Result<Op, GitError> {
    let mut moves: Vec<_> = kept.iter().map(|(name, oid)| RefMove {
        refname: name.clone(),
        old: None,
        new: oid.clone(),
    }).collect();
    if let Some((name, oid)) = snap {
        moves.push(RefMove {
            refname: name.to_string(),
            old: Some(oid.clone()),
            new: Oid::parse(&"0".repeat(oid.as_str().len()))?,
        });
    }
    Ok(Op {
        key: format!("folders:drop:{missing_branch}@missing:{op_id}"),
        op_id,
        kind: "folder-drop".to_string(),
        actor: actor.to_string(),
        reason: format!("drop folder with missing branch {missing_branch}"),
        at,
        moves,
    })
}
