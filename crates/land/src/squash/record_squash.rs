use crate::squash::{squash_applied, squash_op, HookedCommitSquashError, NewSquash, SquashAnswer, SquashError};
use gitio::Git;
use oplog::{apply, new_op_id, unix_now};

pub(crate) fn record_squash(
    git: &Git,
    kind: &str,
    new: NewSquash,
    actor: &str,
) -> Result<SquashAnswer, HookedCommitSquashError> {
    let common = git.common_dir().map_err(SquashError::Git)?;
    let op = squash_op(kind, &new.refname, new.prior.as_ref(), &new.squash.commit, new_op_id(), actor, unix_now());
    squash_applied(apply(git, &common, &op))?;
    Ok(SquashAnswer::Made(new.squash))
}
