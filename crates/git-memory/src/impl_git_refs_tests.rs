// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitObjects, GitRefs, GitRepo};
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
        ("refs/tags/blob", None),
        ("refs/heads/unknown", None),
        ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", None),
        ("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", None),
    ] {
        assert_eq!(git.rev_parse(rev).unwrap().as_ref(), expected, "{rev}");
    }
    for (zero, expected) in [(false, Some(commit.clone())), (true, None)] {
        if zero {
            git.zero_head(git.repo()).unwrap();
        }
        assert_eq!(git.rev_parse("HEAD"), Ok(expected), "zero HEAD: {zero}");
    }
    for rev in [
        "main", "heads/main", &commit.as_str()[..7], "HEAD~1", "HEAD^", "@{-1}",
        "main@{0}", "refs/heads/main~1", &commit.as_str().to_ascii_uppercase(), "",
    ] {
        let result = git.rev_parse(rev);
        assert!(matches!(&result, Err(e) if e.code.is_none() && e.args.is_empty()
            && e.stderr.contains(rev)), "{rev:?}: {result:?}");
    }
}
