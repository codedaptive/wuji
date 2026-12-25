use crate::replay_parent::replay_parent;
use git_memory::GitMemory;
use wuji_api::GitObjects;
use wuji_types::{JoinError, Oid};

fn commit(git: &GitMemory, parents: &[&Oid], message: &str, tree: &Oid) -> Oid {
    let ids: Vec<_> = parents.iter().copied().cloned().collect();
    git.commit_tree(tree, &ids, message, None, None).unwrap()
}

#[test]
fn replay_parent_accepts_single_parents_and_only_first_tree_preserving_merges() {
    let git = GitMemory::new("repo");
    let empty = git.tree_of_files(&[]).unwrap();
    let changed = git.tree_of_files(&[("x".into(), git.write_blob(b"changed").unwrap())]).unwrap();
    let root = commit(&git, &[], "root", &empty);
    let first = commit(&git, &[&root], "first", &changed);
    let partner = commit(&git, &[&root], "partner", &empty);
    let bridge = commit(&git, &[&first, &partner], "bridge", &changed);
    let merge = commit(&git, &[&first, &partner], "merge", &empty);

    for (case, id, expected) in [
        ("single parent", &first, Ok(&root)),
        ("no parents", &root, Err(JoinError::RootCommit(root.clone()))),
        ("first parent tree", &bridge, Ok(&first)),
        ("second parent tree", &merge, Err(JoinError::MergeCommit(merge.clone()))),
    ] {
        let info = git.commit_info(id).unwrap();
        assert_eq!(replay_parent(&git, id, &info), expected, "{case}");
    }
}
