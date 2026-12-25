use crate::LandError;
use crate::SquashError;
use crate::{GitError, JoinError, Oid};

#[derive(Debug)]
pub enum AfterPublishError {
    Git(GitError),
    Squash(SquashError),
    Join(JoinError),
    Land(LandError),
    Unrelated { zone: String, origin: Oid, tip: Oid },
    NoSquashOf { zone: String },
    SquashOfNotInZone { zone: String, squash_of: Oid },
}
