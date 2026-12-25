use crate::attached_checkouts;
use wuji_api::GitFolder;
use wuji_types::PublishError;

pub(crate) fn refuse_checked_out<G: ?Sized + GitFolder>(git: &G, branch: &str) -> Result<(), PublishError> {
    let paths = attached_checkouts(git, branch).map_err(PublishError::Git)?;
    if paths.is_empty() {
        return Ok(());
    }
    Err(PublishError::CheckedOut { branch: branch.to_owned(), paths })
}
