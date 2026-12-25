use crate::RequestBase;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PartnerMerge {
    Merged(RequestBase),
    Conflicted { zone: String, files: Vec<PathBuf> },
}
