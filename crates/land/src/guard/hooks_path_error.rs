//! Why check_hooks_path refused or could not decide.
//! A bare type; hooks_path_error_display_tests checks the Relative and Shared texts, hooks_path_error_source_tests each
//! variant's source. tests/land_rit/check_hooks_path.rs checks the Git text and source through gitio's Display.

use std::path::PathBuf;

use gitio::{ConfigScope, GitError};

/// Why check_hooks_path refused or could not decide.
#[derive(Debug)]
pub enum HooksPathError {
    /// git could not read core.hooksPath.
    Git(GitError),
    /// core.hooksPath as written is a value git resolves per worktree; `value` is that value.
    Relative { value: PathBuf },
    /// core.hooksPath passes the form check but is set in the system or global config, so its folder is shared by
    /// every repository using that config: `value` as written, `scope` and `origin` the file that sets it, `folder`
    /// the hooks folder git resolves it to.
    Shared { value: PathBuf, scope: ConfigScope, origin: PathBuf, folder: PathBuf },
}
