//! HooksPathSetting: core.hooksPath as git uses it, with where it is set, as Git::hooks_path_setting answers it. A
//! declaration only; hooks_path_setting_from_vcs_tests exercises it.

use crate::ConfigScope;
use std::path::PathBuf;

/// core.hooksPath's value and the file that sets it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HooksPathSetting {
    /// The value as written: an empty value is `""` and a line break is kept; it is not resolved as a path.
    pub value: String,
    /// The scope of the file that sets it; an included file takes the scope of the file that includes it.
    pub scope: ConfigScope,
    /// The file that sets it, always absolute; an included file is named itself.
    pub origin: PathBuf,
}
