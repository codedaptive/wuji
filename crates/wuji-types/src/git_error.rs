#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitError {
    pub args: Vec<String>,
    pub code: Option<i32>,
    pub stderr: String,
}

impl std::error::Error for GitError {}
