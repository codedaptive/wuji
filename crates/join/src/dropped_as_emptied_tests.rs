// codechi:test rit
use crate::dropped_as_emptied::dropped_as_emptied;
use crate::fake_call::FakeCall;
use crate::replay_git_fake::ReplayGitFake;
use gitio::{CommitInfo, Oid, Person};

const RUNNING: &str = "1111111111111111111111111111111111111111";
const PARENT: &str = "2222222222222222222222222222222222222222";
const RUNNING_TREE: &str = "3333333333333333333333333333333333333333";
const PARENT_TREE: &str = "4444444444444444444444444444444444444444";
const OTHER_TREE: &str = "5555555555555555555555555555555555555555";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn info(tree: &str) -> CommitInfo {
    CommitInfo {
        tree: oid(tree),
        parents: Vec::new(),
        author: Person { name: "Ana".to_string(), email: "ana@example.com".to_string(), date: None },
        message: "m\n".to_string(),
    }
}

#[test]
fn drops_only_a_commit_whose_merge_equals_the_running_tree_and_that_changed_its_parent() {
    let both = vec![FakeCall::CommitInfo(oid(RUNNING)), FakeCall::CommitInfo(oid(PARENT))];
    // (case, merged tree, source tree, dropped, calls)
    let rows = [
        ("emptied by the replay", RUNNING_TREE, OTHER_TREE, true, both.clone()),
        ("already empty at its source", RUNNING_TREE, PARENT_TREE, false, both),
        ("differs from the running tip", OTHER_TREE, OTHER_TREE, false, vec![FakeCall::CommitInfo(oid(RUNNING))]),
    ];
    for (case, tree, source_tree, dropped, calls) in rows {
        let mut git = ReplayGitFake::default();
        git.commits.insert(oid(RUNNING), info(RUNNING_TREE));
        git.commits.insert(oid(PARENT), info(PARENT_TREE));
        assert_eq!(dropped_as_emptied(&git, &oid(RUNNING), &oid(tree), &oid(PARENT), &oid(source_tree)), Ok(dropped), "{case}");
        assert_eq!(*git.calls.borrow(), calls, "{case}");
    }
}
