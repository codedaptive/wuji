use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{chain_base, resolve_chain, GitError};

pub(crate) fn chain_dir<G: ?Sized + GitRepo + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
    chain: &str,
) -> Result<PathBuf, GitError> {
    let base = chain_base(
        chain,
        || git.toplevel(),
        || git.worktree_list(),
        || git.git_dir(git.repo()),
        || git.common_dir(),
        |path| fs.realpath_forgiving(path),
    )?;
    Ok(match base {
        Some(base) => resolve_chain(chain, &base),
        None => PathBuf::from(chain),
    })
}
