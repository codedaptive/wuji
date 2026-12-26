use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninitRemoval {
    pub hooks: Vec<String>,
    pub folders: Vec<PathBuf>,
    pub branches: Vec<String>,
    pub refs: Vec<String>,
    pub guard_line: Option<String>,
    pub set_aside_left: Vec<wuji_types::SetAsideLeft>,
    pub worktree_config: bool,
    pub remote: Option<String>,
}
