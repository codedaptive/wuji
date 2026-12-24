use crate::landing::LandError;
use crate::squash::SquashError;
use wuji_types::{GitError, JoinError, Oid};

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
