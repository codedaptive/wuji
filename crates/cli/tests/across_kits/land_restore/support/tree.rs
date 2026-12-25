use super::git_oid;
use wuji_types::Oid;
use std::path::Path;

pub fn tree(repo: &Path, bytes: &[u8]) -> Oid {
    let blob = git_oid(repo, &["hash-object", "-w", "--stdin"], Some(bytes));
    git_oid(repo, &["mktree"], Some(format!("100644 blob {blob}\tfile\n").as_bytes()))
}
