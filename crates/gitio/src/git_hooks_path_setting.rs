//! Git::hooks_path_setting: core.hooksPath as git uses it, with where it is set. It asks ccvcslib's question 92
//! (`config_origin`) in the repository and converts its answer with hooks_path_setting_from_vcs.
//! tests/typed/hooks_path_setting.rs covers it (unset, each scope, empty, and a local value over a global one).

use crate::hooks_path_setting_from_vcs::hooks_path_setting_from_vcs;
use crate::{Git, GitError, HooksPathSetting};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// core.hooksPath as git uses it for `repo`: the last value git reads, so a value in the repository's own
    /// configuration over a global one answers Local. None when no file sets it; else its value as written (empty
    /// included), the scope of the file that sets it, and that file's absolute path.
    pub fn hooks_path_setting(&self) -> Result<Option<HooksPathSetting>, GitError> {
        hooks_path_setting_from_vcs(GitVcs::default().config_origin(&self.repo, "core.hooksPath"))
    }
}
