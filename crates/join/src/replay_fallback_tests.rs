// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use git_memory::GitMemory;
use system_memory::Memory;
use wuji_api::GitObjects;
use wuji_types::{MappedCommit, MappedReplay, Oid, Receipts, ReplayResult};

fn replay(git: &GitMemory, base: &Oid, tip: &Oid, onto: &Oid) -> MappedReplay {
    replay_fallback(git, base, tip, onto, Remembering::On(&Memory::new()), &Receipts(&|_| false)).unwrap().answer
}

#[test]
fn empty_range_is_clean_at_onto() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[]);
    assert_eq!(replay(&git, &base, &base, &onto), MappedReplay {
        result: ReplayResult::Clean(onto), mapped: vec![],
    });
}

#[test]
fn three_clean_commits_chain_each_onto_the_last_new_commit() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("z", "keep")]);
    let a = commit(&git, &[&base], "a", &[("x", "1")]);
    let b = commit(&git, &[&a], "b", &[("x", "2")]);
    let c = commit(&git, &[&b], "c", &[("x", "3")]);
    let result = replay(&git, &base, &c, &onto);
    let first = commit(&git, &[&onto], "a", &[("x", "1"), ("z", "keep")]);
    let second = commit(&git, &[&first], "b", &[("x", "2"), ("z", "keep")]);
    let last = commit(&git, &[&second], "c", &[("x", "3"), ("z", "keep")]);
    assert_eq!(result, MappedReplay {
        result: ReplayResult::Clean(last.clone()),
        mapped: vec![
            MappedCommit { source: a, replayed: first },
            MappedCommit { source: b, replayed: second },
            MappedCommit { source: c, replayed: last },
        ],
    });
}

#[test]
fn clean_commits_chain_through_a_bridge_merge() {
    let git = GitMemory::new("repo");
    let partner = commit(&git, &[], "partner", &[]);
    let base = commit(&git, &[&partner], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("z", "keep")]);
    let a = commit(&git, &[&base], "a", &[("x", "1")]);
    let b = commit(&git, &[&a, &partner], "bridge", &[("x", "1")]);
    let c = commit(&git, &[&b], "c", &[("x", "2")]);
    let result = replay(&git, &base, &c, &onto);
    let ReplayResult::Clean(tip) = result.result else { panic!() };
    let last = git.commit_info(&tip).unwrap();
    assert_eq!(last.tree, tree(&git, &[("x", "2"), ("z", "keep")]));
    let bridge = git.commit_info(&last.parents[0]).unwrap();
    let first = bridge.parents[0].clone();
    assert_eq!(bridge.parents, vec![first.clone(), partner]);
    assert_eq!(bridge.tree, tree(&git, &[("x", "1"), ("z", "keep")]));
    assert_eq!(git.commit_info(&first).unwrap().parents, vec![onto]);
    assert_eq!(result.mapped, vec![
        MappedCommit { source: a, replayed: first },
        MappedCommit { source: b, replayed: last.parents[0].clone() },
        MappedCommit { source: c, replayed: tip },
    ]);
}

#[test]
fn conflict_on_the_second_stops_with_the_state_and_never_touches_the_third() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[("x.txt", "ours")]);
    let a = commit(&git, &[&base], "a", &[("a", "1")]);
    let b = commit(&git, &[&a], "b", &[("a", "1"), ("x.txt", "theirs")]);
    let c = commit(&git, &[&b], "c", &[("c", "3")]);
    let result = replay(&git, &base, &c, &onto);
    let files = [("a", "1"), ("x.txt", "ours")];
    let first = commit(&git, &[&onto], "a", &files);
    assert_eq!(result, MappedReplay {
        result: ReplayResult::Conflicted {
            commit: b, replayed_tip: first.clone(), remaining: vec![c],
            tree: tree(&git, &files), files: vec!["x.txt".into()],
        },
        mapped: vec![MappedCommit { source: a, replayed: first }],
    });
}
