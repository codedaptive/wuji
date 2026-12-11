//! ConfigScope::word: the scope's name as git writes it.

use crate::ConfigScope;

impl ConfigScope {
    /// The word `git config --show-scope` prints for this scope: `system`, `global`, `local` or `worktree`.
    pub fn word(&self) -> &'static str {
        match self {
            ConfigScope::System => "system",
            ConfigScope::Global => "global",
            ConfigScope::Local => "local",
            ConfigScope::Worktree => "worktree",
        }
    }
}
