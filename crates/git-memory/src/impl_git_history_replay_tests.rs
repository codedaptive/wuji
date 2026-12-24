// codechi:test zut
use crate::replay_support::{branches, replay_tip, tree};
use crate::GitMemory;
use wuji_api::GitObjects;

#[test]
fn replay() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let (base, onto, emptied) = branches(&git);
    let unchanged = git.tree_of(&base).unwrap();
    let empty = git.commit_tree(&unchanged, std::slice::from_ref(&base), "empty", None, None).unwrap();
    let changed = tree(&git, "real change");
    let real = git.commit_tree(&changed, std::slice::from_ref(&emptied), "real", None, None).unwrap();
    let onto_tree = git.tree_of(&onto).unwrap();
    let root = git.commit_tree(&onto_tree, &[], "root", None, None).unwrap();
    let extra = git.write_blob(b"extra").unwrap();
    let extra_tree = git.tree_of_files(&[("extra".into(), extra.clone())]).unwrap();
    let added_root = git.commit_tree(&extra_tree, &[], "added root", None, None).unwrap();
    let onto_file = git.write_blob(b"changed").unwrap();
    let both = git.tree_of_files(&[("extra".into(), extra), ("file".into(), onto_file)]).unwrap();
    for (name, tip, kept) in [
        ("refs/heads/emptied", emptied, None),
        ("refs/heads/empty", empty, Some((onto_tree.clone(), "empty"))),
        ("refs/heads/mixed", real, Some((changed, "real"))),
        ("refs/heads/root", root, None),
        ("refs/heads/added-root", added_root, Some((both, "added root"))),
    ] {
        let new = replay_tip(&git, &base, &onto, tip, name);
        let Some((expected_tree, message)) = kept else {
            assert_eq!(new, onto, "{name}");
            continue;
        };
        assert_ne!(new, onto, "{name}");
        let info = git.commit_info(&new).unwrap();
        assert_eq!(info.parents, std::slice::from_ref(&onto), "{name}");
        assert_eq!(info.tree, expected_tree, "{name}");
        assert_eq!(info.message, message, "{name}");
    }
}
