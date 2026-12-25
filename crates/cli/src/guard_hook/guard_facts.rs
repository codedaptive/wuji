use wuji_types::{RefFacts, RefMove};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardFacts {
    pub moves: Option<Vec<RefMove>>,
    pub packs: Vec<RefFacts>,
}
