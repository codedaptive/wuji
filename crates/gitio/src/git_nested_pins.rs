//! Git::nested_pins: the nested repositories a folder's index records. It asks ccvcslib's question 20
//! (`nested_repository_pins`) in the folder and converts the answer into NestedPins (nested_pins_from_vcs_tests.rs).

use crate::in_folder::in_folder;
use crate::nested_pins_from_vcs::nested_pins_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{GitError, NestedPin};

impl Git {
    /// Every nested repository the index of `folder`'s working copy records, whatever folder of it `folder` is, each
    /// once, sorted by path, its path from the top of the working copy, with the commit it pins (an unmerged one: its
    /// merged entry's, else its lowest stage's). An index with none gives an empty list. Writes nothing.
    pub fn nested_pins(&self, folder: &Path) -> Result<Vec<NestedPin>, GitError> {
        nested_pins_from_vcs(in_folder(folder, || GitVcs::default().nested_repository_pins(folder))?)
    }
}
