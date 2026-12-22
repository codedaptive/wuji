// codechi:test rit
//! Save rules and saved paths through real snapshots, commits and op logs.
use crate::support::{blob, run, tree_names, write, Fixture};
use oplog::read_op_log;
use snapshot::{
    save, save_from_snapshot, snapshot_folder, RefusedPath, SaveError, SaveRule, SavedChange, SavedPath,
    DEFAULT_SIZE_CAP,
};
use std::{fs, path::PathBuf};

#[test]
fn saved_paths_are_the_ordered_changes_in_the_commit() {
    let f = Fixture::new(&[("src/deleted", b"old"), ("src/modified", b"old")]);
    fs::remove_file(f.repo.path.join("src/deleted")).unwrap();
    write(&f.repo.path, "src/modified", b"new");
    write(&f.repo.path, "src/a.b", b"added");
    write(&f.repo.path, "src/a/b", b"added");

    let saved = save(&f.repo.path, &f.target, "Save changes", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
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
    write(&f.repo.path, "root-new", b"root work");
    write(&f.repo.path, "srcx/f", b"outside work");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let records_before = read_op_log(&f.common).unwrap().records.len();
    let index_before = run(&f.git, &["write-tree"]);
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };

    let error = save(&f.repo.path, &f.target, "Refuse outside", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err();
    match error {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "root-new".into(), why: "outside the request's paths".into() },
            RefusedPath { path: "srcx/f".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.head.clone()));
    assert_eq!(read_op_log(&f.common).unwrap().records.len(), records_before);
    assert_eq!(run(&f.git, &["write-tree"]), index_before);
    assert_eq!(f.git.read_ref(&f.refname).unwrap(), Some(snap.commit.clone()));
    let tree = f.git.commit_info(&snap.commit).unwrap().tree;
    assert_eq!(blob(&f.git, &tree, "root-new"), b"root work");
    assert_eq!(blob(&f.git, &tree, "srcx/f"), b"outside work");
}

#[test]
fn patterns_refuse_with_the_last_matching_pattern_and_keep_exceptions() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, ".env", b"secret");
    write(&f.repo.path, "src/.env.local", b"secret");
    write(&f.repo.path, "src/.env.example", b"example");
    let rule = SaveRule {
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
        ..SaveRule::default()
    };
    match save(&f.repo.path, &f.target, "Refuse secrets", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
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
    write(&f.repo.path, ".env", b"secret");
    write(&f.repo.path, "clean", b"clean");
    let rule = SaveRule {
        named: vec![".".into()],
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
        ..SaveRule::default()
    };
    let result = save(&f.repo.path, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule);
    assert!(matches!(&result, Err(SaveError::PathsRefused { .. })), "expected PathsRefused, got {result:?}");
    match result.unwrap_err() {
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
    write(&f.repo.path, "srcx/.env.local", b"secret");
    write(&f.repo.path, "srcx/f", b"clean");
    let rule = SaveRule {
        named: vec!["srcx".into()],
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
        ..SaveRule::default()
    };
    let result = save(&f.repo.path, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule);
    assert!(matches!(&result, Err(SaveError::PathsRefused { .. })), "expected PathsRefused, got {result:?}");
    match result.unwrap_err() {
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
    write(&f.repo.path, "srcx/.env.local", b"secret");
    write(&f.repo.path, "srcx/f", b"clean");
    let rule = SaveRule {
        named: vec!["srcx/.env.local".into()],
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
        ..SaveRule::default()
    };
    let saved = save(&f.repo.path, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "srcx/.env.local".into(), change: SavedChange::Added }]);
}

#[test]
fn named_folder_outside_allowed_commits_its_clean_file() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "srcx/f", b"clean");
    let rule = SaveRule {
        allowed: vec!["src".into()], named: vec!["srcx".into()],
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
    };
    let saved = save(&f.repo.path, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "srcx/f".into(), change: SavedChange::Added }]);
}

#[test]
fn deleting_a_refused_pattern_is_saved() {
    let f = Fixture::new(&[("src/k.pem", b"old key")]);
    fs::remove_file(f.repo.path.join("src/k.pem")).unwrap();
    let rule = SaveRule { refuse: vec!["**/*.pem".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Delete key", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/k.pem".into(), change: SavedChange::Deleted }]);
}

#[test]
fn empty_allowed_paths_permit_a_root_file() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "new-root", b"zone work");
    let saved = save(&f.repo.path, &f.target, "Save root", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "new-root".into(), change: SavedChange::Added }]);
}

#[test]
fn unchanged_save_has_no_saved_paths() {
    let f = Fixture::new(&[]);
    let saved = save(&f.repo.path, &f.target, "Nothing changed", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!saved.written);
    assert_eq!(saved.saved, vec![]);
}

#[test]
fn refused_snapshot_takes_precedence_over_a_moved_branch() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "outside", b"captured work");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f.repo.path, "foreign.txt", b"foreign work");
    run(&f.git, &["add", "foreign.txt"]);
    run(&f.git, &["commit", "-m", "Foreign commit"]);
    let foreign = f.git.rev_parse("HEAD").unwrap().unwrap();
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };

    match save_from_snapshot(&f.repo.path, &f.target, "Save captured", &f.head, snap, &rule).unwrap_err() {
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
    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, Some("request-branch")).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    assert!(!folder.join("outside").exists());
    write(&folder, "outside/new", b"outside work\n");
    let rule = SaveRule { allowed: vec!["keep".into()], named: vec!["outside/new".into()], ..SaveRule::default() };

    let saved = save(&folder, &f.target, "Save named outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "outside/new".into(), change: SavedChange::Added }]);
    let head = git.rev_parse("HEAD").unwrap().unwrap();
    let tree = git.commit_info(&head).unwrap().tree;
    assert_eq!(blob(&git, &tree, "outside/new"), b"outside work\n");
    assert_eq!(run(&git, &["ls-files", "-t", "--", "outside/new"]), b"H outside/new\n");
    assert_eq!(fs::read(folder.join("outside/new")).unwrap(), b"outside work\n");
    assert!(!folder.join("outside/hidden").exists());
}

#[test]
fn named_file_commits_only_its_change_and_leaves_other_work_unsaved() {
    let f = Fixture::new(&[("other", b"old other"), ("selected", b"old selected")]);
    write(&f.repo.path, "selected", b"new selected");
    write(&f.repo.path, "other", b"new other");
    write(&f.repo.path, "new", b"new file");
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"M\tselected\n");
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Modified }]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f.git, &tree, "selected"), b"new selected");
    assert_eq!(blob(&f.git, &tree, "other"), b"old other");
    assert_eq!(tree_names(&f.git, &tree), ["other", "root.txt", "selected"]);
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b" M other\n?? new\n");
    assert_eq!(run(&f.git, &["write-tree"]), run(&f.git, &["rev-parse", "HEAD^{tree}"]));
}

#[test]
fn named_dot_commits_the_whole_snapshot() {
    let f = Fixture::new(&[("deleted", b"old"), ("modified", b"old"), ("src/deleted", b"old")]);
    fs::remove_file(f.repo.path.join("deleted")).unwrap();
    fs::remove_file(f.repo.path.join("src/deleted")).unwrap();
    write(&f.repo.path, "modified", b"new");
    write(&f.repo.path, "added", b"new");
    write(&f.repo.path, "src/added", b"new");
    let rule = SaveRule { named: vec![".".into()], ..SaveRule::default() };
    let outcome = save(&f.repo.path, &f.target, "Save whole folder", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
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
    write(&f.repo.path, "src/a", b"new");
    write(&f.repo.path, "src/b", b"added");
    write(&f.repo.path, "srcx/f", b"outside");
    let rule = SaveRule { named: vec!["src".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Save folder", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"M\tsrc/a\nA\tsrc/b\n");
    assert_eq!(saved.saved, vec![
        SavedPath { path: "src/a".into(), change: SavedChange::Modified },
        SavedPath { path: "src/b".into(), change: SavedChange::Added },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f.git, &tree, "srcx/f"), b"old");
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b" M srcx/f\n");
}

#[test]
fn unnamed_refused_pattern_does_not_block_or_enter_save() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "selected", b"selected");
    write(&f.repo.path, ".env", b"secret");
    let rule = SaveRule { named: vec!["selected".into()], refuse: vec!["**/.env".into()], ..SaveRule::default() };
    let result = save(&f.repo.path, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule);
    assert!(result.is_ok(), "unnamed refused pattern must not block save: {result:?}");
    let saved = result.unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Added }]);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"A\tselected\n");
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b"?? .env\n");
}

#[test]
fn unnamed_outside_path_does_not_block_or_enter_save() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "src/selected", b"selected");
    write(&f.repo.path, "outside", b"outside");
    let rule = SaveRule { allowed: vec!["src".into()], named: vec!["src/selected".into()], ..SaveRule::default() };
    let result = save(&f.repo.path, &f.target, "Save selected", &[], DEFAULT_SIZE_CAP, &rule);
    assert!(result.is_ok(), "unnamed outside path must not block save: {result:?}");
    let saved = result.unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/selected".into(), change: SavedChange::Added }]);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"A\tsrc/selected\n");
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b"?? outside\n");
}

#[test]
fn named_deletion_is_committed_without_other_changes() {
    let f = Fixture::new(&[("deleted", b"old"), ("other", b"old")]);
    fs::remove_file(f.repo.path.join("deleted")).unwrap();
    write(&f.repo.path, "other", b"new");
    let rule = SaveRule { named: vec!["deleted".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Delete selected", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "deleted".into(), change: SavedChange::Deleted }]);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"D\tdeleted\n");
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f.git, &tree), ["other", "root.txt"]);
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b" M other\n");
}

#[test]
fn unchanged_named_path_leaves_branch_and_repairs_index() {
    let f = Fixture::new(&[("selected", b"same"), ("other", b"old")]);
    write(&f.repo.path, "other", b"new");
    run(&f.git, &["add", "other"]);
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Nothing named changed", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(!saved.written);
    assert!(saved.saved.is_empty());
    assert!(saved.change_id.is_none());
    assert_eq!(saved.commit, f.head);
    assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.head.clone()));
    assert_eq!(run(&f.git, &["write-tree"]), run(&f.git, &["rev-parse", "HEAD^{tree}"]));
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b" M other\n");
    let snap = f.git.read_ref(&f.refname).unwrap().unwrap();
    assert_eq!(blob(&f.git, &f.git.commit_info(&snap).unwrap().tree, "other"), b"new");
}

#[test]
fn named_file_from_snapshot_commits_only_captured_selection() {
    let f = Fixture::new(&[("selected", b"old"), ("other", b"old")]);
    write(&f.repo.path, "selected", b"captured");
    write(&f.repo.path, "other", b"other work");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f.repo.path, "selected", b"later");
    let rule = SaveRule { named: vec!["selected".into()], ..SaveRule::default() };
    let saved = save_from_snapshot(&f.repo.path, &f.target, "Save captured selection", &f.head, snap, &rule).unwrap().outcome;
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "selected".into(), change: SavedChange::Modified }]);
    assert_eq!(run(&f.git, &["diff", "--name-status", "HEAD^", "HEAD"]), b"M\tselected\n");
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(blob(&f.git, &tree, "selected"), b"captured");
    assert_eq!(blob(&f.git, &tree, "other"), b"old");
    assert_eq!(run(&f.git, &["status", "--porcelain=v1"]), b" M other\n M selected\n");
    assert_eq!(run(&f.git, &["write-tree"]), run(&f.git, &["rev-parse", "HEAD^{tree}"]));
}

#[test]
fn named_file_replaced_by_folder_matches_snapshot_shape() {
    let f = Fixture::new(&[("p", b"old file"), ("other", b"old")]);
    fs::remove_file(f.repo.path.join("p")).unwrap();
    write(&f.repo.path, "p/a", b"new child");
    write(&f.repo.path, "other", b"new");
    let rule = SaveRule { named: vec!["p".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Save folder shape", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: "p".into(), change: SavedChange::Deleted },
        SavedPath { path: "p/a".into(), change: SavedChange::Added },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f.git, &tree), ["other", "p/a", "root.txt"]);
    assert_eq!(blob(&f.git, &tree, "p/a"), b"new child");
    assert_eq!(blob(&f.git, &tree, "other"), b"old");
}

#[test]
fn named_folder_replaced_by_file_matches_snapshot_shape() {
    let f = Fixture::new(&[("p/a", b"old child"), ("other", b"old")]);
    fs::remove_file(f.repo.path.join("p/a")).unwrap();
    fs::remove_dir(f.repo.path.join("p")).unwrap();
    write(&f.repo.path, "p", b"new file");
    write(&f.repo.path, "other", b"new");
    let rule = SaveRule { named: vec!["p".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Save file shape", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: "p".into(), change: SavedChange::Added },
        SavedPath { path: "p/a".into(), change: SavedChange::Deleted },
    ]);
    let tree = f.git.commit_info(&saved.commit).unwrap().tree;
    assert_eq!(tree_names(&f.git, &tree), ["other", "p", "root.txt"]);
    assert_eq!(blob(&f.git, &tree, "p"), b"new file");
    assert_eq!(blob(&f.git, &tree, "other"), b"old");
}

#[test]
fn sparse_folder_refuses_a_new_file_outside_the_cone_and_keeps_it_in_the_snapshot() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, Some("request-branch")).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    assert!(!folder.join("outside").exists());
    write(&folder, "outside/new", b"outside work\n");
    let index_path = run(&git, &["rev-parse", "--path-format=absolute", "--git-path", "index"]);
    let index_path = PathBuf::from(std::str::from_utf8(&index_path).unwrap().trim_end());
    let index_before = fs::read(&index_path).unwrap();
    let stage_before = run(&git, &["ls-files", "--stage"]);
    let records_before = read_op_log(&f.common).unwrap().records.len();
    let rule = SaveRule { allowed: vec!["keep".into()], ..SaveRule::default() };

    match save(&folder, &f.target, "Refuse outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside/new".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(git.read_ref("refs/heads/request-branch").unwrap(), Some(f.head.clone()));
    assert_eq!(git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(fs::read(&index_path).unwrap(), index_before);
    assert_eq!(run(&git, &["ls-files", "--stage"]), stage_before);
    let records = read_op_log(&f.common).unwrap().records;
    assert_eq!(records.len(), records_before + 2);
    assert!(records[records_before..].iter().all(|record| record.kind == "snapshot"));
    let snap = f.git.read_ref(&f.refname).unwrap().unwrap();
    let tree = f.git.commit_info(&snap).unwrap().tree;
    assert_eq!(blob(&git, &tree, "outside/new"), b"outside work\n");
    assert_eq!(tree_names(&git, &tree), ["keep/base", "outside/hidden", "outside/new", "root.txt"]);
    assert_eq!(fs::read(folder.join("outside/new")).unwrap(), b"outside work\n");
    assert!(!folder.join("outside/hidden").exists());
}
