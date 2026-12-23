// codechi:test zut
use super::replay_commit_tests::commit;
use crate::count_empty::count_empty;
use git_memory::GitMemory;

macro_rules! count_cases {
    ($($name:ident: $tip:ident => $expected:literal),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let git = GitMemory::new("repo");
            let base = commit(&git, &[], "base", &[]);
            let a = commit(&git, &[&base], "a", &[("x", "1")]);
            let b = commit(&git, &[&a], "empty", &[("x", "1")]);
            let c = commit(&git, &[&base], "c", &[("x", "2")]);
            let tip = match stringify!($tip) {
                "base" => base.clone(),
                "changed" => commit(&git, &[&a], "changed", &[("x", "2")]),
                "after_empty" => commit(&git, &[&b], "after", &[("x", "2")]),
                "root" => commit(&git, &[], "other", &[]),
                "first" => commit(&git, &[&a, &c], "merge", &[("x", "1")]),
                "second" => commit(&git, &[&a, &c], "merge", &[("x", "2")]),
                _ => unreachable!(),
            };
            assert_eq!(count_empty(&git, &base, &tip), Ok($expected));
        })+
    };
}

count_cases! {
    count_empty_no_commits: base => 0,
    count_empty_nonempty_commits: changed => 0,
    count_empty_one_among_others: after_empty => 1,
    count_empty_root_is_not_empty: root => 0,
    count_empty_merge_equal_to_first: first => 1,
    count_empty_merge_equal_only_to_second: second => 0,
}
