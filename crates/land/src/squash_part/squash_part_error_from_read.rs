use wuji_types::{AfterPublishError, GitError, HookedCommitSquashError, SquashError, SquashPartError};

pub(crate) fn squash_part_error_from_read(error: AfterPublishError) -> SquashPartError {
    let squash = |e: SquashError| SquashPartError::Squash(HookedCommitSquashError::Squash(e));
    match error {
        AfterPublishError::Git(e) => squash(SquashError::Git(e)),
        AfterPublishError::Squash(e) => squash(e),
        AfterPublishError::Join(e) => SquashPartError::Join(e),
        e @ (AfterPublishError::Land(_)
        | AfterPublishError::Unrelated { .. }
        | AfterPublishError::NoSquashOf { .. }
        | AfterPublishError::SquashOfNotInZone { .. }) => {
            squash(SquashError::Git(GitError { args: vec![], code: None, stderr: e.to_string() }))
        }
    }
}
