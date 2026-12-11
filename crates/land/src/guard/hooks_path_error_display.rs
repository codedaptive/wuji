//! How a hooks-path refusal reads: git's failure, the relative value and why one install cannot guard it, or the
//! shared value, the config file that sets it and the folder every repository using that config shares.

use std::fmt;

use gitio::ConfigScope;

use super::HooksPathError;

impl fmt::Display for HooksPathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HooksPathError::Git(e) => write!(f, "git could not read core.hooksPath: {e}"),
            HooksPathError::Relative { value } => write!(
                f,
                "core.hooksPath is \"{}\", not an absolute path: git resolves a relative hooks path in each folder, so \
                 one install cannot guard them all",
                value.display()
            ),
            HooksPathError::Shared { value, scope, origin, folder } => write!(
                f,
                "core.hooksPath is \"{}\", set in the {} git config ({}): every repository that uses that config \
                 shares the hooks folder {}",
                value.display(),
                scope_word(*scope),
                origin.display(),
                folder.display()
            ),
        }
    }
}

/// The scope as git's own `--show-scope` names it.
fn scope_word(scope: ConfigScope) -> &'static str {
    match scope {
        ConfigScope::System => "system",
        ConfigScope::Global => "global",
        ConfigScope::Local => "local",
        ConfigScope::Worktree => "worktree",
    }
}
