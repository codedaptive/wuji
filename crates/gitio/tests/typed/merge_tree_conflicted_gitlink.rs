// codechi:test zit
use wuji_api::{GitHistory, GitRepo};
use crate::fixture::{commit, repo, tree};
use crate::support::raw_opts;
use gitio::Git;
use std::path::PathBuf;
use testkit::{raw_git, RawGitOpts};
use wuji_types::{MergeTreeOutcome, Oid};

fn gitlink_tree(git: &Git, id: &Oid) -> Oid {
    let mut opts = raw_opts();
    opts.env.push(("GIT_INDEX_FILE".into(), git.repo().join(".git/gitlink-fixture-index").into_os_string()));
    raw_git(&git.repo(), &["read-tree", "--empty"], &opts);
    let blob = raw_git(&git.repo(), &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(b"same\n".to_vec()), ..raw_opts()
    });
    let blob = String::from_utf8(blob.stdout).unwrap();
    raw_git(&git.repo(), &["update-index", "--add", "--cacheinfo", "100644", blob.trim_end(), "a"], &opts);
    raw_git(&git.repo(), &["update-index", "--add", "--cacheinfo", "160000", id.as_str(), "module"], &opts);
    let result = raw_git(&git.repo(), &["write-tree"], &opts);
    Oid::parse(String::from_utf8(result.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn merge_tree_conflicted_gitlink() {
    let r = repo();
    let empty = tree(&r.git, &[]);
    let s0 = commit(&r.git, &empty, &[], "s0\n");
    let s1 = commit(&r.git, &empty, &[], "s1\n");
    let s2 = commit(&r.git, &empty, &[], "s2\n");
    let base = commit(&r.git, &gitlink_tree(&r.git, &s0), &[], "base\n");
    let ours = commit(&r.git, &gitlink_tree(&r.git, &s1), std::slice::from_ref(&base), "ours\n");
    let theirs = commit(&r.git, &gitlink_tree(&r.git, &s2), std::slice::from_ref(&base), "theirs\n");
    let MergeTreeOutcome::Conflicted { files, .. } = r.git.merge_tree(&base, Some(&base), &ours, &theirs).unwrap() else {
        panic!("expected conflict");
    };
    assert_eq!(files, vec![PathBuf::from("module")]);
}
