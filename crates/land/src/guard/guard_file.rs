use crate::LandRefs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFile {
    pub refs: LandRefs,
    pub chain: Option<String>,
    pub protected: Vec<String>,
}
