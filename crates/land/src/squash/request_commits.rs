use crate::squash::{commit_subject, read_wuji_request};
use wuji_api::{GitHistory, GitObjects};
use wuji_types::{Oid, SquashError};

pub(crate) fn request_commits<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    source: &Oid,
) -> Result<Vec<(String, Option<String>)>, SquashError> {
    git.rev_list(base, source)
        .map_err(SquashError::Git)?
        .iter()
        .map(|commit| {
            let message = git.commit_info(commit).map_err(SquashError::Git)?.message;
            let request = read_wuji_request(git, &message)?;
            Ok((commit_subject(&message), request))
        })
        .collect()
}
