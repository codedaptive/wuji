// codechi:test zut
use crate::GitMemory;
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, ReplayOutcome};

fn tree(git: &GitMemory, text: &str) -> Oid {
    let blob = git.write_blob(text.as_bytes()).unwrap();
    git.tree_of_files(&[("file".into(), blob)]).unwrap()
}

pub(super) fn branches(git: &GitMemory) -> (Oid, Oid, Oid) {
    let base = git.commit_tree(&tree(git, "base"), &[], "base", None, None).unwrap();
    let changed = tree(git, "changed");
    let child = |message| git.commit_tree(&changed, std::slice::from_ref(&base), message, None, None).unwrap();
    let onto = child("onto");
    let emptied = child("topic");
    (base, onto, emptied)
}

pub(super) fn replay_tip(git: &GitMemory, base: &Oid, onto: &Oid, tip: Oid, name: &str) -> Oid {
    git.update_refs(&[RefUpdate { refname: name.into(), old: None, new: tip.clone() }]).unwrap();
    let ReplayOutcome::Replayed(updates) = git.replay(onto, onto, base, name).unwrap() else {
        panic!("unexpected conflict: {name}");
    };
    let [update] = updates.as_slice() else { panic!("expected one update: {name}") };
    assert_eq!(update.refname, name);
    assert_eq!(update.old, Some(tip));
    update.new.clone()
}

#[test]
fn replay() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let (base, onto, emptied) = branches(&git);
    let unchanged = git.tree_of(&base).unwrap();
    let empty = git.commit_tree(&unchanged, std::slice::from_ref(&base), "empty", None, None).unwrap();
    let changed = tree(&git, "real change");
    let real = git.commit_tree(&changed, std::slice::from_ref(&emptied), "real", None, None).unwrap();
    for (name, tip, kept) in [
        ("refs/heads/emptied", emptied, None),
        ("refs/heads/empty", empty, Some((git.tree_of(&onto).unwrap(), "empty"))),
        ("refs/heads/mixed", real, Some((changed, "real"))),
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
