use crate::make_partner_merge_settling::merge_partner_in;
use crate::Receipts;
use gitio::{MergeTreeOutcome, Oid};

#[test]
fn later_conflict_takes_receipts_from_the_zone_and_leaves_other_conflicts() {
    use crate::replay_git_fake::ReplayGitFake;
    use gitio::{CommitInfo, Person};
    let id = |n: &str| Oid::parse(&n.repeat(40)).unwrap();
    let mut git = ReplayGitFake::default();
    let (zone, running, partner, tree, fixed) = (id("1"), id("2"), id("3"), id("4"), id("5"));
    git.commits.insert(
        zone.clone(),
        CommitInfo {
            tree: id("6"),
            parents: vec![],
            message: String::new(),
            author: Person {
                name: "a".into(),
                email: "a@example.org".into(),
                date: None,
            },
        },
    );
    git.merges.insert(
        partner.clone(),
        MergeTreeOutcome::Conflicted {
            tree,
            files: vec!["validation/jin/x.json".into(), "src/main.rs".into()],
        },
    );
    git.tree_with_paths = Some(Ok(fixed.clone()));
    let result = merge_partner_in(
        &git,
        &zone,
        &running,
        &partner,
        &Receipts(&|p| p.starts_with("validation/jin")),
    )
    .unwrap();
    assert_eq!(
        result.answer,
        MergeTreeOutcome::Conflicted {
            tree: fixed,
            files: vec!["src/main.rs".into()]
        }
    );
    assert_eq!(result.settled, vec![std::path::PathBuf::from("validation/jin/x.json")]);
}
