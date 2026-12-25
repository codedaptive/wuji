#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolutionsPutBack {
    pub put_back: Vec<String>,
    pub kept: Vec<String>,
}
