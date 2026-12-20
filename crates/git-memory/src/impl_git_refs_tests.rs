// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::RefUpdate;

#[test]
fn rev_parse() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let blob = git.write_blob(b"a").unwrap();
    let tree = git.tree_of_files(&[("a".into(), blob.clone())]).unwrap();
    let commit = git.commit_tree(&tree, &[], "root", None, None).unwrap();
    git.update_refs(&[
        RefUpdate { refname: "refs/tags/blob".into(), old: None, new: blob.clone() },
        RefUpdate { refname: "refs/heads/main".into(), old: None, new: commit.clone() },
    ]).unwrap();
    for (rev, expected) in [
        (blob.as_str(), None), (tree.as_str(), None), (commit.as_str(), Some(&commit)),
        ("refs/tags/blob", None), ("HEAD", Some(&commit)),
    ] {
        assert_eq!(git.rev_parse(rev).unwrap().as_ref(), expected, "{rev}");
    }
}
