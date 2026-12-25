use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::system_version::SystemVersion;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

impl Git {
    pub(crate) fn system_version(&self) -> Result<SystemVersion, GitError> {
        let answer = GitVcs::default().system_version(&self.repo).map_err(git_error_from_vcs_error)?;
        Ok(SystemVersion { found: answer.found, meets_write_floor: answer.meets_write_floor })
    }
}
