use wuji_types::{GitError, Oid, PushLease, PushRef, RefMove};

pub(crate) fn push_ref_moves(pushes: &[PushRef]) -> Result<Vec<RefMove>, GitError> {
    let null = Oid::parse("0000000000000000000000000000000000000000")?;
    Ok(pushes
        .iter()
        .map(|push| RefMove {
            refname: push.refname.clone(),
            old: match &push.lease {
                PushLease::At(oid) => Some(oid.clone()),
                PushLease::Absent | PushLease::Unleased => None,
            },
            new: push.new.clone().unwrap_or_else(|| null.clone()),
        })
        .collect())
}
