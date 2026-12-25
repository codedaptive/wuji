use crate::fixture::{commit, tree};
use crate::support::raw_opts;
use gitio::Git;
use testkit::{raw_git, RawGitOpts};
use wuji_types::Oid;

/// A tree with all five entry kinds, built independently with git's index.
pub fn special_tree(git: &Git) -> Oid {
    let initial = tree(git, &[("file", b"old file\n"), ("dir/keep", b"keep\n")]);
    let sub_commit = commit(git, &initial, &[], "nested\n");
    raw_git(&git.repo, &["read-tree", initial.as_str()], &raw_opts());
    let blob = raw_git(&git.repo, &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(b"old executable or link\n".to_vec()), ..raw_opts()
    });
    let blob = String::from_utf8(blob.stdout).unwrap();
    for (mode, id, path) in [
        ("100755", blob.trim(), "exec"),
        ("120000", blob.trim(), "link"),
        ("160000", sub_commit.as_str(), "sub"),
    ] {
        raw_git(&git.repo, &["update-index", "--add", "--cacheinfo", mode, id, path], &raw_opts());
    }
    let result = raw_git(&git.repo, &["write-tree"], &raw_opts());
    Oid::parse(String::from_utf8(result.stdout).unwrap().trim()).unwrap()
}
