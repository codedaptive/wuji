// codechi:test zut
use super::replay_commit_tests::commit;
use crate::range_has_merge::range_has_merge;
use git_memory::GitMemory;

#[test]
fn only_a_merge_inside_the_range_counts() {
    let git = GitMemory::new("repo");
    let root = commit(&git, &[], "root", &[]);
    let one = commit(&git, &[&root], "one", &[("x", "1")]);
    let two = commit(&git, &[&one], "two", &[("x", "2")]);
    let side = commit(&git, &[&root], "side", &[("y", "1")]);
    let merge = commit(&git, &[&one, &side], "merge", &[("x", "1")]);
    let after = commit(&git, &[&merge], "after", &[("x", "3")]);
    for (case, base, tip, expected) in [
        ("linear range", &root, &two, false),
        ("merge in range", &root, &after, true),
        ("merge reachable only from base", &merge, &after, false),
        ("empty range", &two, &two, false),
    ] {
        assert_eq!(range_has_merge(&git, base, tip), Ok(expected), "{case}");
    }
}
