use std::path::PathBuf;

use super::DirFd;

pub(crate) enum AncestorWalk {
    Reached(DirFd),
    Symlink(PathBuf),
    Missing,
    Failed(String),
    Unopened(String),
}
