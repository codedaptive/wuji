use crate::{GitError, Version};

impl Version {
    pub fn parse(stdout: &[u8]) -> Result<Version, GitError> {
        let refuse = || {
            GitError::refusal(
                Vec::new(),
                format!("unrecognised `git version` output: {:?}", String::from_utf8_lossy(stdout)),
            )
        };
        let text = std::str::from_utf8(stdout).map_err(|_| refuse())?;
        let number = text
            .trim()
            .strip_prefix("git version ")
            .and_then(|rest| rest.split_whitespace().next())
            .ok_or_else(refuse)?;
        let mut parts = number.split('.');
        let mut next = |required: bool| match parts.next() {
            Some(part) if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) => part.parse::<u32>().ok(),
            Some(_) => None,
            None if required => None,
            None => Some(0),
        };
        match (next(true), next(true), next(false)) {
            (Some(major), Some(minor), Some(patch)) => Ok(Version { major, minor, patch }),
            _ => Err(refuse()),
        }
    }
}
