use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::in_folder::in_folder;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;
use wuji_types::{GitError, Oid};

pub(crate) fn git_set_index(git: &Git, folder: &Path, tree: &Oid) -> Result<(), GitError> {
    in_folder(folder, || -> Result<(), GitError> {
        let vcs = GitVcs::default();
        let id = Revision(tree.as_str().to_string());
        vcs.set_index(folder, &peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))?)
            .map_err(git_error_from_vcs_error)
    })
}
