//! ConfigScope: the level of git's configuration a setting came from, as Git::hooks_path_setting answers it. A
//! declaration only; hooks_path_setting_from_vcs_tests exercises it, and config_scope_word gives its word.

/// The scope of the file that sets a configuration key, as `git config --show-scope` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigScope {
    /// The system file: `$(prefix)/etc/gitconfig`, or the file `GIT_CONFIG_SYSTEM` names.
    System,
    /// The user's file: `~/.gitconfig` or `$XDG_CONFIG_HOME/git/config`, or the file `GIT_CONFIG_GLOBAL` names.
    Global,
    /// The repository's own file: `config` in its common git folder (`.git/config` in a plain working copy).
    Local,
    /// The working tree's own file: `config.worktree` in its git folder, read where `extensions.worktreeConfig` is on.
    Worktree,
}
