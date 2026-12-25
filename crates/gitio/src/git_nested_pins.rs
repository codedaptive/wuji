use crate::in_folder::in_folder;
use crate::nested_pins_from_vcs::nested_pins_from_vcs;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{GitError, NestedPin};

pub(crate) fn git_nested_pins(folder: &Path) -> Result<Vec<NestedPin>, GitError> {
    nested_pins_from_vcs(in_folder(folder, || GitVcs::default().nested_repository_pins(folder))?)
}
