#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HookedCommitRefusal {
    pub hook: &'static str,
    pub code: i32,
    pub output: String,
}
