use std::path::PathBuf;

use wuji_types::HooksPathSetting;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HooksPathVerdict {
    Passes,
    Relative(PathBuf),
    Shared(HooksPathSetting),
}
