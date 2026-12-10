//! NestedPin: one nested repository a folder's index records, with the commit it pins. A declaration only;
//! nested_pins_from_vcs_tests exercises it.

use crate::Oid;
use std::path::PathBuf;

/// A nested repository the index records, as Git::nested_pins returns it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPin {
    /// Its path from the top of the working copy, with git's forward slashes.
    pub path: PathBuf,
    /// The commit the index pins it at.
    pub commit: Oid,
}
