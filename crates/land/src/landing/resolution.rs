//! Resolution: the commit a landing on a resolution landed on and the files it resolved. A bare type with no sibling
//! test; landing_resolutions_tests builds it, and landing_zit's resolution.rs exercises it through
//! land_batch_checked_with_resolution.

use gitio::Oid;
use std::path::PathBuf;

/// `commit` is the resolution commit whose tree the landing merge took; `paths` are the files the landing merge
/// conflicted on after its receipt paths were settled, in merge-tree's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolution {
    pub commit: Oid,
    pub paths: Vec<PathBuf>,
}
