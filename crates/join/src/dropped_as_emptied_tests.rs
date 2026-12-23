// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::dropped_as_emptied::dropped_as_emptied;
use git_memory::GitMemory;

#[test]
fn drops_only_a_commit_whose_merge_equals_the_running_tree_and_that_changed_its_parent() {
    let git = GitMemory::new("repo");
    let parent = commit(&git, &[], "parent", &[]);
    let running = commit(&git, &[&parent], "running", &[("x", "same"), ("y", "keep")]);
    let current = tree(&git, &[("x", "same"), ("y", "keep")]);
    let empty = tree(&git, &[]);
    let source = tree(&git, &[("x", "same")]);
    for (case, merged, original, dropped) in [
        ("emptied by the replay", &current, &source, true),
        ("already empty at its source", &current, &empty, false),
        ("differs from the running tip", &source, &source, false),
    ] {
        assert_eq!(dropped_as_emptied(&git, &running, merged, &parent, original), Ok(dropped), "{case}");
    }
}
