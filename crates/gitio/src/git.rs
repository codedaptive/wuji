use std::path::PathBuf;
use wuji_types::MergeRules;

#[derive(Clone, Debug)]
pub struct Git {
    pub(crate) repo: PathBuf,
    pub(crate) merge: MergeRules,
}
