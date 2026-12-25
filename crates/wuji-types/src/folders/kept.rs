use super::ContentOn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub ref_name: String,
    pub on: ContentOn,
}
