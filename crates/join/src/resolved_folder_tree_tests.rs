// codechi:test zut
use super::replay_commit_tests::{commit, tree};
use crate::join_state::JoinState;
use crate::resolved_folder_tree::resolved_folder_tree;
use wuji_types::JoinRunError;
use git_memory::GitMemory;
use std::path::PathBuf;

fn state(git: &GitMemory) -> JoinState {
    let onto = commit(git, &[], "onto", &[]);
    let request_tip = commit(git, &[&onto], "request", &[
        ("old/c.md", "old"), ("src/a.rs", "old"), ("other", "request"),
    ]);
    JoinState {
        request_ref: "refs/heads/request/r1".into(),
        request_tip: request_tip.clone(),
        onto: onto.clone(), replayed_tip: onto, commit: request_tip,
        tree: tree(git, &[("other", "conflict")]),
        remaining: vec![], files: vec!["src/a.rs".into()],
        all_files: vec!["old/c.md".into(), "src/a.rs".into()],
        files_written: true, rebased_to: None, folder_tree: None,
        base: None, base_before: None, resolutions: vec![],
    }
}

#[test]
fn builds_the_old_tips_tree_with_every_rounds_paths_from_the_callers_tree() {
    let git = GitMemory::new("repo");
    let caller = tree(&git, &[("old/c.md", "first"), ("src/a.rs", "second"), ("other", "caller")]);
    let result = resolved_folder_tree(&git, &state(&git), &caller).unwrap();
    assert_eq!(result, tree(&git, &[("old/c.md", "first"), ("src/a.rs", "second"), ("other", "request")]));
}

#[test]
fn an_earlier_rounds_path_that_became_a_folder_is_refused_naming_it() {
    let git = GitMemory::new("repo");
    let caller = tree(&git, &[("old/c.md/child", "nested")]);
    let answer = resolved_folder_tree(&git, &state(&git), &caller);
    let Err(JoinRunError::ConflictedPathIsFolder { path }) = answer else { panic!("{answer:?}") };
    assert_eq!(path, PathBuf::from("old/c.md"));
}
