#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub path: String,
    pub start: Option<usize>,
    pub count: Option<usize>,
    pub why: String,
}
