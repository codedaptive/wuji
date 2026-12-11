//! The word git itself uses for a configuration scope, as the guard's and init's reports print it.
//! scope_word_tests checks each scope against git's word.

use gitio::ConfigScope;

/// "system", "global", "local" or "worktree": the names `git config --show-scope` prints.
pub fn scope_word(scope: ConfigScope) -> &'static str {
    match scope {
        ConfigScope::System => "system",
        ConfigScope::Global => "global",
        ConfigScope::Local => "local",
        ConfigScope::Worktree => "worktree",
    }
}
