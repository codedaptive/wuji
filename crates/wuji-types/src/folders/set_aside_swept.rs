use std::path::PathBuf;

use super::SetAsideLeft;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetAsideSwept {
    pub deleted: Vec<PathBuf>,
    pub left: Vec<SetAsideLeft>,
}
