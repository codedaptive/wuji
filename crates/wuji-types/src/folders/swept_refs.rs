use std::path::PathBuf;

use super::{HeldFolder, UnreachableFolder};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweptRefs {
    pub deleted: Vec<String>,
    pub gone: Vec<PathBuf>,
    pub unreachable: Vec<UnreachableFolder>,
    pub held: Vec<HeldFolder>,
}
