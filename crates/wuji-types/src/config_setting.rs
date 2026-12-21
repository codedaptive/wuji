use crate::ConfigScope;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigSetting {
    pub value: String,
    pub scope: ConfigScope,
    pub origin: PathBuf,
}
