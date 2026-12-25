use crate::squash::{hooked_message_reads_back, read_wuji_trailer_pairs};
use wuji_api::{GitFolder, GitObjects};
use wuji_types::{HookedCommitOutcome, HookedCommitSquashError, Oid, SquashError, WujiTrailerError, WUJI_CHANGE_ID_KEY};

pub(crate) fn hooked_squash_commit<G: ?Sized + GitObjects + GitFolder>(
    git: &G,
    tree: &Oid,
    origin: &Oid,
    composed: &str,
    trailers: &[(String, String)],
    requests: &[String],
) -> Result<(Oid, String), HookedCommitSquashError> {
    let outcome =
        git.commit_with_hooks(tree, std::slice::from_ref(origin), composed, None, None).map_err(SquashError::Git)?;
    let (commit, hooked) = match outcome {
        HookedCommitOutcome::Refused(refusal) => return Err(HookedCommitSquashError::Refused(refusal)),
        HookedCommitOutcome::Committed { commit, message } => (commit, message),
    };
    let pairs = match read_wuji_trailer_pairs(git, &hooked) {
        Ok((pairs, _)) => pairs,
        Err(WujiTrailerError::Git(error)) => return Err(SquashError::Git(error).into()),
        Err(WujiTrailerError::ChangeId(_)) => {
            return Err(HookedCommitSquashError::Unreadable { part: WUJI_CHANGE_ID_KEY.to_string(), message: hooked })
        }
    };
    if let Err(part) = hooked_message_reads_back(trailers, &pairs, requests, &hooked) {
        return Err(HookedCommitSquashError::Unreadable { part, message: hooked });
    }
    Ok((commit, hooked))
}
