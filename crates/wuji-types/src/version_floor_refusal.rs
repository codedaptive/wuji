use crate::{GitError, Version};

impl Version {
    pub fn floor_refusal(self) -> GitError {
        GitError::refusal(
            Vec::new(),
            format!(
                "git {}.{}.{} found; ccwuji needs git {}.{} or newer",
                self.major,
                self.minor,
                self.patch,
                Version::FLOOR.major,
                Version::FLOOR.minor
            ),
        )
    }
}
