// codechi:test zit
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRepo};
use crate::fixture::{commit, repo, tree};
use gitio::Git;
use std::{fs, path::{Path, PathBuf}};
use wuji_types::MergeTreeOutcome;

#[test]
fn linked_worktree_reads_common_info_attributes() {
    crate::rows([("with info/attributes", true), ("without", false)], |with_attributes| {
        let r = repo();
        let base = commit(&r.git, &tree(&r.git, &[("CHANGELOG.md", b"base\n")]), &[], "base\n");
        let zone = commit(&r.git, &tree(&r.git, &[("CHANGELOG.md", b"base\nzone\n")]),
            std::slice::from_ref(&base), "zone\n");
        let request = commit(&r.git, &tree(&r.git, &[("CHANGELOG.md", b"base\nrequest\n")]),
            std::slice::from_ref(&base), "request\n");
        let path = r.path.join("linked");
        r.git.worktree_add(&path, &zone, Some("zone")).unwrap();
        let linked = Git::new(&path);
        let common = linked.common_dir().unwrap();
        assert_eq!(common, r.git.common_dir().unwrap());
        assert_ne!(common, linked.git_dir(&path).unwrap());
        if with_attributes {
            fs::create_dir_all(common.join("info")).unwrap();
            fs::write(common.join("info/attributes"), b"CHANGELOG.md merge=union\n").unwrap();
        }
        let outcome = linked.merge_tree(&zone, Some(&base), &zone, &request).unwrap();
        if with_attributes {
            let MergeTreeOutcome::Clean(tree) = outcome else { panic!("expected clean merge") };
            let blob = linked.tree_entry(&tree, Path::new("CHANGELOG.md")).unwrap().unwrap();
            assert_eq!(linked.object_bytes(&[blob]).unwrap(), vec![b"base\nzone\nrequest\n".to_vec()]);
        } else {
            let MergeTreeOutcome::Conflicted { files, .. } = outcome else { panic!("expected conflict") };
            assert_eq!(files, vec![PathBuf::from("CHANGELOG.md")]);
        }
    });
}
