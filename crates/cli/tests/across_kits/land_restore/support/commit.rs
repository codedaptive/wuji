use super::git_oid;
use wuji_types::Oid;
use std::path::Path;

pub fn commit(repo: &Path, tree: &Oid, parents: &[Oid], message: &str) -> Oid {
    let mut args = vec!["commit-tree", tree.as_str()];
    for parent in parents { args.extend(["-p", parent.as_str()]); }
    git_oid(repo, &args, Some(message.as_bytes()))
}
