use wuji_api::{GitObjects, GitHistory};
use wuji_types::{GitError, Oid};

pub(crate) fn count_empty<G: ?Sized + GitObjects + GitHistory>(git: &G, base: &Oid, tip: &Oid) -> Result<usize, GitError> {
    let mut empty = 0;
    for commit in git.rev_list(base, tip)? {
        let info = git.commit_info(&commit)?;
        if let Some(parent) = info.parents.first() {
            if git.commit_info(parent)?.tree == info.tree {
                empty += 1;
            }
        }
    }
    Ok(empty)
}
