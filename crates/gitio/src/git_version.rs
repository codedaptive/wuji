use crate::Git;
use wuji_types::{GitError, Version};

pub(crate) fn git_version(git: &Git) -> Result<Version, GitError> {
    let answer = git.system_version()?;
    let release = Version::parse(format!("git version {}", answer.found).as_bytes())?;
    if answer.meets_write_floor {
        Ok(release)
    } else {
        Err(release.floor_refusal())
    }
}
