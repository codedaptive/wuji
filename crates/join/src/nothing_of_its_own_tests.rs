// codechi:test zut
use super::replay_commit_tests::commit;
use crate::nothing_of_its_own::nothing_of_its_own;
use git_memory::GitMemory;

#[test]
fn nothing_of_its_own_rows() {
    let mut failures = Vec::new();
    for (label, expected) in [("changed and put back", true), ("no commits", false), ("tree differs", false)] {
        let row = std::panic::catch_unwind(|| {
            let git = GitMemory::new("/repo");
            let base = commit(&git, &[], "base", &[("file", "base")]);
            let changed = commit(&git, &[&base], "changed", &[("file", "changed")]);
            let tip = match label {
                "changed and put back" => commit(&git, &[&changed], "put back", &[("file", "base")]),
                "no commits" => base.clone(),
                _ => changed,
            };
            assert_eq!(nothing_of_its_own(&git, &base, &tip).unwrap(), expected, "{label}");
        });
        if row.is_err() { failures.push(label); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
