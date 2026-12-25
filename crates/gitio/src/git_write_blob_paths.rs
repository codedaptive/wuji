use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::in_folder::in_folder;
use crate::peeled_tree::peeled_tree;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::{Path, PathBuf};
use wuji_types::{GitError, Oid, path_text};

pub(crate) fn git_write_blob_paths(git: &Git, folder: &Path, tree: &Oid, paths: &[PathBuf]) -> Result<(), GitError> {
    let texts = paths.iter().map(|path| path_text(path)).collect::<Result<Vec<_>, _>>()?;
    in_folder(folder, || -> Result<(), GitError> {
        let vcs = GitVcs::default();
        let id = Revision(tree.as_str().to_string());
        vcs.write_paths_from(folder, &peeled_tree(vcs.tree_with_paths(folder, &id, &id, &[]))?, &texts)
            .map_err(git_error_from_vcs_error)
    })
}
