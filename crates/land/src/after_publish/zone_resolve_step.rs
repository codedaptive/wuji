use std::path::PathBuf;
use wuji_types::{MarkedFile, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ZoneResolveStep {
    NothingToResolve,
    Finish { new_tip: Oid, folder_tree: Oid },
    Stale { expected: Oid, actual: Option<Oid> },
    Apply { new_tip: Oid, folder_tree: Oid },
    WriteFiles { tree: Oid, files: Vec<PathBuf> },
    StillMarked(Vec<MarkedFile>),
    Continue { tree: Oid },
}
