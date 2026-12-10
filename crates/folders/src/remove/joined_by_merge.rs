//! The joined decision for a branch not contained in its zone, from git's merge of its tip into the zone tip
//! (SPEC-folders WO-folders-5 "Joined").

use std::path::{Path, PathBuf};

/// True when every path in `conflicted` (the merge's conflicted paths) and every path in `differing` (the paths where
/// the merge's tree differs from the zone tip's) is a receipt path by `receipts`: the zone already holds what the
/// request's own commits change, but for receipts a later run rewrites. Any other path is work the zone lacks: false.
pub(crate) fn joined_by_merge(conflicted: &[PathBuf], differing: &[PathBuf], receipts: &dyn Fn(&Path) -> bool) -> bool {
    conflicted.iter().chain(differing).all(|path| receipts(path))
}
