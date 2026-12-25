// codechi:test rit
use crate::support::{blob, move_branch, op_records, read_file, read_ref, remove, tree_names, tree_of, write, Fixture};
use snapshot::{save, save_from_snapshot, saved_paths, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs};
use wuji_types::{
    GitError, Oid, RefusedPath, SaveError, SaveRule, SavedChange, SavedPath, SnapshotError, StatusPaths,
    DEFAULT_SIZE_CAP,
};

fn secret_patterns() -> Vec<String> {
    ["**/.env", "**/.env.*", "!**/.env.example", "!**/.env.sample"].map(String::from).to_vec()
}

fn files_changed_by(f: &Fixture, commit: &Oid) -> Vec<PathBuf> {
    let base = f.git.tree_of(&f.head).unwrap();
    f.git.changed_files(&base, &f.git.commit_info(commit).unwrap().tree).unwrap()
}

#[test]
fn saved_paths_are_the_ordered_changes_in_the_commit() {
    let f = Fixture::new(&[("src/deleted", b"old"), ("src/modified", b"old")]);
    remove(&f, "src/deleted");
    write(&f, "src/modified", b"new");
    write(&f, "src/a.b", b"added");
    write(&f, "src/a/b", b"added");
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save changes", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: PathBuf::from("src/a.b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/a/b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/deleted"), change: SavedChange::Deleted },
        SavedPath { path: PathBuf::from("src/modified"), change: SavedChange::Modified },
    ]);
}

#[test]
fn outside_paths_refuse_without_a_save_and_keep_the_snapshot() {
    let f = Fixture::new(&[]);
    write(&f, "root-new", b"root work");
    write(&f, "srcx/f", b"outside work");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let records_before = op_records(&f);
    let index_before = f.git.index_tree(&f.top).unwrap();
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Refuse outside", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "root-new".into(), why: "outside the request's paths".into() },
            RefusedPath { path: "srcx/f".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(op_records(&f), records_before);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    assert_eq!(read_ref(&f, &f.refname), Some(snap.commit.clone()));
    let tree = f.git.commit_info(&snap.commit).unwrap().tree;
    assert_eq!(blob(&f, &tree, "root-new"), b"root work");
    assert_eq!(blob(&f, &tree, "srcx/f"), b"outside work");
}

#[test]
fn patterns_refuse_with_the_last_matching_pattern_and_keep_exceptions() {
    let f = Fixture::new(&[]);
    write(&f, ".env", b"secret");
    write(&f, "src/.env.local", b"secret");
    write(&f, "src/.env.example", b"example");
    let rule = SaveRule { refuse: secret_patterns(), ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Refuse secrets", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: ".env".into(), why: "matches **/.env".into() },
            RefusedPath { path: "src/.env.local".into(), why: "matches **/.env.*".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
}

#[test]
fn named_dot_refuses_a_matching_path_without_committing() {
    let f = Fixture::new(&[]);
    write(&f, ".env", b"secret");
    write(&f, "clean", b"clean");
    let rule = SaveRule { named: vec![".".into()], refuse: secret_patterns(), ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: ".env".into(), why: "matches **/.env".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
}

#[test]
fn named_folder_refuses_a_matching_descendant_without_committing() {
    let f = Fixture::new(&[]);
    write(&f, "srcx/.env.local", b"secret");
    write(&f, "srcx/f", b"clean");
    let rule = SaveRule { named: vec!["srcx".into()], refuse: secret_patterns(), ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "srcx/.env.local".into(), why: "matches **/.env.*".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
}

#[test]
fn exactly_named_matching_file_is_committed() {
    let f = Fixture::new(&[]);
    write(&f, "srcx/.env.local", b"secret");
    write(&f, "srcx/f", b"clean");
    let rule = SaveRule { named: vec!["srcx/.env.local".into()], refuse: secret_patterns(), ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "srcx/.env.local".into(), change: SavedChange::Added }]);
}

#[test]
fn named_folder_outside_allowed_commits_its_clean_file() {
    let f = Fixture::new(&[]);
    write(&f, "srcx/f", b"clean");
    let rule = SaveRule { allowed: vec!["src".into()], named: vec!["srcx".into()], refuse: secret_patterns() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "srcx/f".into(), change: SavedChange::Added }]);
}

#[test]
fn deleting_a_refused_pattern_is_saved() {
    let f = Fixture::new(&[("src/k.pem", b"old key")]);
    remove(&f, "src/k.pem");
    let rule = SaveRule { refuse: vec!["**/*.pem".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Delete key", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/k.pem".into(), change: SavedChange::Deleted }]);
}

#[test]
fn empty_allowed_paths_permit_a_root_file() {
    let f = Fixture::new(&[]);
    write(&f, "new-root", b"zone work");
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save root", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "new-root".into(), change: SavedChange::Added }]);
}

#[test]
fn unchanged_save_has_no_saved_paths() {
    let f = Fixture::new(&[]);
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Nothing changed", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!saved.written);
    assert_eq!(saved.saved, vec![]);
}

#[test]
fn refused_snapshot_takes_precedence_over_a_moved_branch() {
    let f = Fixture::new(&[]);
    write(&f, "outside", b"captured work");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let foreign_tree = tree_of(&f, &[("root.txt", b"base\n"), ("foreign.txt", b"foreign work")]);
    let foreign = move_branch(&f, &foreign_tree, "Foreign commit");
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };
    match save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &f.head, snap, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused before BranchMoved, got {other:?}"),
    }
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(foreign));
}

#[test]
fn save_named_new_file_outside_cone_is_saved_and_kept() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    assert_eq!(read_file(&f, "outside/hidden"), None);
    write(&f, "outside/new", b"outside work\n");
    let rule = SaveRule { allowed: vec!["keep".into()], named: vec!["outside/new".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save named outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "outside/new".into(), change: SavedChange::Added }]);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(saved.commit.clone()));
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f, &tree, "outside/new"), b"outside work\n");
    assert_eq!(blob(&f, &tree, "outside/hidden"), b"hidden original\n");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), tree);
    assert_eq!(read_file(&f, "outside/new"), Some(b"outside work\n".to_vec()));
    assert_eq!(read_file(&f, "outside/hidden"), None);
}

#[test]
fn named_file_commits_only_its_change_and_leaves_other_work_unsaved() {
    let f = Fixture::new(&[("other", b"old other"), ("selected", b"old selected")]);
    write(&f, "selected", b"new selected");
    write(&f, "other", b"new other");
    write(&f, "new", b"new file");
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("selected")]);
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Modified }]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f, &tree, "selected"), b"new selected");
    assert_eq!(blob(&f, &tree, "other"), b"old other");
    assert_eq!(tree_names(&f, &tree), ["other", "root.txt", "selected"]);
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { changed: vec!["other".into()], untracked: vec!["new".into()], conflicted: vec![] }
    );
    assert_eq!(f.git.index_tree(&f.top).unwrap(), tree);
}

#[test]
fn named_dot_commits_the_whole_snapshot() {
    let f = Fixture::new(&[("deleted", b"old"), ("modified", b"old"), ("src/deleted", b"old")]);
    remove(&f, "deleted");
    remove(&f, "src/deleted");
    write(&f, "modified", b"new");
    write(&f, "added", b"new");
    write(&f, "src/added", b"new");
    let rule = SaveRule { named: vec![".".into()], ..SaveRule::default() };
    let outcome = save(f.git, &f.log, &*f.files, &f.target, "Save whole folder", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(outcome.written);
    assert_eq!(outcome.saved, vec![
        SavedPath { path: "added".into(), change: SavedChange::Added },
        SavedPath { path: "deleted".into(), change: SavedChange::Deleted },
        SavedPath { path: "modified".into(), change: SavedChange::Modified },
        SavedPath { path: "src/added".into(), change: SavedChange::Added },
        SavedPath { path: "src/deleted".into(), change: SavedChange::Deleted },
    ]);
    assert_eq!(f.git.commit_info(&outcome.commit).unwrap().tree, outcome.tree);
}

#[test]
fn named_folder_commits_its_changed_descendants_only() {
    let f = Fixture::new(&[("src/a", b"old"), ("srcx/f", b"old")]);
    write(&f, "src/a", b"new");
    write(&f, "src/b", b"added");
    write(&f, "srcx/f", b"outside");
    let rule = SaveRule { named: vec!["src".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save folder", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("src/a"), PathBuf::from("src/b")]);
    assert_eq!(saved.saved, vec![
        SavedPath { path: "src/a".into(), change: SavedChange::Modified },
        SavedPath { path: "src/b".into(), change: SavedChange::Added },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f, &tree, "srcx/f"), b"old");
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { changed: vec!["srcx/f".into()], ..StatusPaths::default() }
    );
}

#[test]
fn unnamed_refused_pattern_does_not_block_or_enter_save() {
    let f = Fixture::new(&[]);
    write(&f, "selected", b"selected");
    write(&f, ".env", b"secret");
    let rule = SaveRule { named: vec!["selected".into()], refuse: vec!["**/.env".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Added }]);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("selected")]);
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { untracked: vec![".env".into()], ..StatusPaths::default() }
    );
}

#[test]
fn unnamed_outside_path_does_not_block_or_enter_save() {
    let f = Fixture::new(&[]);
    write(&f, "src/selected", b"selected");
    write(&f, "outside", b"outside");
    let rule = SaveRule { allowed: vec!["src".into()], named: vec!["src/selected".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/selected".into(), change: SavedChange::Added }]);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("src/selected")]);
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { untracked: vec!["outside".into()], ..StatusPaths::default() }
    );
}

#[test]
fn named_deletion_is_committed_without_other_changes() {
    let f = Fixture::new(&[("deleted", b"old"), ("other", b"old")]);
    remove(&f, "deleted");
    write(&f, "other", b"new");
    let rule = SaveRule { named: vec!["deleted".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Delete selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "deleted".into(), change: SavedChange::Deleted }]);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("deleted")]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f, &tree), ["other", "root.txt"]);
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { changed: vec!["other".into()], ..StatusPaths::default() }
    );
}

#[test]
fn unchanged_named_path_leaves_branch_and_repairs_index() {
    let f = Fixture::new(&[("selected", b"same"), ("other", b"old")]);
    write(&f, "other", b"new");
    let staged = tree_of(&f, &[("other", b"new"), ("root.txt", b"base\n"), ("selected", b"same")]);
    f.git.set_index(&f.top, &staged).unwrap();
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Nothing named changed", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(!saved.written);
    assert!(saved.saved.is_empty());
    assert!(saved.change_id.is_none());
    assert_eq!(saved.commit, f.head);
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), f.git.tree_of(&f.head).unwrap());
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { changed: vec!["other".into()], ..StatusPaths::default() }
    );
    let snap = read_ref(&f, &f.refname).unwrap();
    assert_eq!(blob(&f, &f.git.commit_info(&snap).unwrap().tree, "other"), b"new");
}

#[test]
fn named_file_from_snapshot_commits_only_captured_selection() {
    let f = Fixture::new(&[("selected", b"old"), ("other", b"old")]);
    write(&f, "selected", b"captured");
    write(&f, "other", b"other work");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f, "selected", b"later");
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save captured selection", &f.head, snap, &rule).unwrap().outcome;
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Modified }]);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("selected")]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f, &tree, "selected"), b"captured");
    assert_eq!(blob(&f, &tree, "other"), b"old");
    assert_eq!(
        f.git.status_paths(&f.top).unwrap(),
        StatusPaths { changed: vec!["other".into(), "selected".into()], ..StatusPaths::default() }
    );
    assert_eq!(f.git.index_tree(&f.top).unwrap(), tree);
}

#[test]
fn named_file_replaced_by_folder_matches_snapshot_shape() {
    let f = Fixture::new(&[("p", b"old file"), ("other", b"old")]);
    remove(&f, "p");
    write(&f, "p/a", b"new child");
    write(&f, "other", b"new");
    let rule = SaveRule { named: vec!["p".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save folder shape", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: "p".into(), change: SavedChange::Deleted },
        SavedPath { path: "p/a".into(), change: SavedChange::Added },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f, &tree), ["other", "p/a", "root.txt"]);
    assert_eq!(blob(&f, &tree, "p/a"), b"new child");
    assert_eq!(blob(&f, &tree, "other"), b"old");
}

#[test]
fn named_folder_replaced_by_file_matches_snapshot_shape() {
    let f = Fixture::new(&[("p/a", b"old child"), ("other", b"old")]);
    remove(&f, "p");
    write(&f, "p", b"new file");
    write(&f, "other", b"new");
    let rule = SaveRule { named: vec!["p".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save file shape", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: "p".into(), change: SavedChange::Added },
        SavedPath { path: "p/a".into(), change: SavedChange::Deleted },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f, &tree), ["other", "p", "root.txt"]);
    assert_eq!(blob(&f, &tree, "p"), b"new file");
    assert_eq!(blob(&f, &tree, "other"), b"old");
}

#[test]
fn sparse_folder_refuses_a_new_file_outside_the_cone_and_keeps_it_in_the_snapshot() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    assert_eq!(read_file(&f, "outside/hidden"), None);
    write(&f, "outside/new", b"outside work\n");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let rule = SaveRule { allowed: vec!["keep".into()], ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Refuse outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside/new".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(read_ref(&f, "refs/heads/main"), Some(f.head.clone()));
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    let records = op_records(&f);
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|record| record.kind == "snapshot"));
    let tree = f.git.commit_info(&read_ref(&f, &f.refname).unwrap()).unwrap().tree;
    assert_eq!(blob(&f, &tree, "outside/new"), b"outside work\n");
    assert_eq!(tree_names(&f, &tree), ["keep/base", "outside/hidden", "outside/new", "root.txt"]);
    assert_eq!(read_file(&f, "outside/new"), Some(b"outside work\n".to_vec()));
    assert_eq!(read_file(&f, "outside/hidden"), None);
}

#[test]
fn a_refused_save_never_reaches_the_commit_step() {
    let f = Fixture::new(&[]);
    write(&f, "outside", b"work\n");
    let failure = GitError::refusal(vec![], "commit must not be attempted");
    f.git.fail_once("commit_with_hooks", failure.clone());
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };
    match save(f.git, &f.log, &*f.files, &f.target, "Refuse outside", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    let tree = f.git.tree_of(&f.head).unwrap();
    assert_eq!(f.git.commit_with_hooks(&tree, &[f.head.clone()], "probe", None, None).err(), Some(failure));
}

#[test]
fn a_named_folder_with_a_trailing_dot_is_the_same_folder() {
    let f = Fixture::new(&[("src/a", b"old"), ("srcx/f", b"old")]);
    write(&f, "src/a", b"new");
    write(&f, "srcx/f", b"outside");
    let rule = SaveRule { named: vec!["src/.".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save folder", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/a".into(), change: SavedChange::Modified }]);
    assert_eq!(files_changed_by(&f, &saved.commit), vec![PathBuf::from("src/a")]);
}

#[test]
fn a_named_save_returns_the_snapshot_tree_and_not_the_commit_tree() {
    let f = Fixture::new(&[("other", b"old other"), ("selected", b"old selected")]);
    write(&f, "selected", b"new selected");
    write(&f, "other", b"new other");
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save(f.git, &f.log, &*f.files, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    let commit_tree = f.git.commit_info(&saved.commit).unwrap().tree;
    let snapshot_tree = f.git.commit_info(&read_ref(&f, &f.refname).unwrap()).unwrap().tree;
    assert_eq!(saved.tree, snapshot_tree);
    assert_ne!(saved.tree, commit_tree);
    assert_eq!(blob(&f, &saved.tree, "other"), b"new other");
    assert_eq!(blob(&f, &commit_tree, "other"), b"old other");
}

#[test]
fn a_named_save_from_snapshot_returns_the_snapshot_tree_and_not_the_commit_tree() {
    let f = Fixture::new(&[("other", b"old other"), ("selected", b"old selected")]);
    write(&f, "selected", b"new selected");
    write(&f, "other", b"new other");
    let snap = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let snapshot_tree = snap.tree.clone();
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save_from_snapshot(f.git, &f.log, &f.target, "Save selected", &f.head, snap, &rule).unwrap().outcome;
    let commit_tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(saved.tree, snapshot_tree);
    assert_ne!(saved.tree, commit_tree);
    assert_eq!(blob(&f, &saved.tree, "other"), b"new other");
    assert_eq!(blob(&f, &commit_tree, "other"), b"old other");
}

#[test]
fn saved_paths_is_the_git_error_when_listing_changes_or_reading_a_path_kind_fails() {
    for (label, method, skip) in [
        ("changed_files", "changed_files", 0),
        ("path_kind", "path_kind", 0),
        ("path_kind after", "path_kind", 1),
    ] {
        let f = Fixture::new(&[]);
        let head_tree = f.git.tree_of(&f.head).unwrap();
        let tree = tree_of(&f, &[("root.txt", b"changed\n")]);
        let failure = GitError::refusal(vec![method.into()], "failed");
        f.git.fail_once_after(method, skip, failure.clone());
        match saved_paths(f.git, &head_tree, &tree) {
            Err(SnapshotError::Git(error)) => assert_eq!(error, failure, "{label}"),
            other => panic!("{label}: expected Git, got {other:?}"),
        }
    }
}
