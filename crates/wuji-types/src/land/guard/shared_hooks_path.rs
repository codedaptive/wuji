use std::path::PathBuf;

use crate::ConfigScope;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedHooksPath {
    pub value: PathBuf,
    pub scope: ConfigScope,
    pub origin: PathBuf,
    pub folder: PathBuf,
}
