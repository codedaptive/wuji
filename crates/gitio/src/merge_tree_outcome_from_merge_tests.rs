// codechi:test zut
use crate::merge_tree_outcome_from_merge::merge_tree_outcome_from_merge;
use ccvcslib::{MergeOutcome, Revision};
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome, Oid};

const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn converts_merge_outcomes() {
    let tree = || Revision(TREE.into());
    let oid = || Oid::parse(TREE).unwrap();
    let cases = [
        (
            "clean",
            vec!["clean-args".into()],
            MergeOutcome::Clean { tree: tree() },
            Ok(MergeTreeOutcome::Clean(oid())),
        ),
        (
            "conflicted keeps path order",
            vec!["conflict-args".into()],
            MergeOutcome::Conflicted { tree: tree(), paths: vec!["z.txt".into(), "a/b c.md".into()] },
            Ok(MergeTreeOutcome::Conflicted {
                tree: oid(),
                files: vec![PathBuf::from("z.txt"), PathBuf::from("a/b c.md")],
            }),
        ),
        (
            "conflicted without paths returns the git error",
            vec!["--attr-source=a".into(), "merge-tree".into(), "--write-tree".into(), "-z".into(), "--name-only".into(), "a".into(), "b".into()],
            MergeOutcome::Conflicted { tree: tree(), paths: vec![] },
            Err(GitError {
                args: vec!["--attr-source=a".into(), "merge-tree".into(), "--write-tree".into(), "-z".into(), "--name-only".into(), "a".into(), "b".into()],
                code: Some(1),
                stderr: "git reported a merge conflict but named no conflicted path".to_string(),
            }),
        ),
    ];
    for (name, args, outcome, expected) in cases {
        assert_eq!(merge_tree_outcome_from_merge(args, outcome), expected, "{name}");
    }
}
