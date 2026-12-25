use std::path::PathBuf;

use wuji_types::ConfigSetting;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HooksPathVerdict {
    Passes,
    Relative(PathBuf),
    Shared(ConfigSetting),
}
