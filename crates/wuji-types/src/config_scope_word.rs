use crate::ConfigScope;

impl ConfigScope {
    pub fn word(&self) -> &'static str {
        match self {
            ConfigScope::System => "system",
            ConfigScope::Global => "global",
            ConfigScope::Local => "local",
            ConfigScope::Worktree => "worktree",
        }
    }
}
