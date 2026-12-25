// codechi:test rit
use crate::support::{blob, op_records, read_file, read_ref, set_ref, tree_names, tree_of, write, Fixture};
use snapshot::{commit_paths, folder_saved_state, save, snapshot_folder};
use std::path::PathBuf;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{CommitPathsOutcome, Oid, SaveRule, SavedChange, SavedPath, DEFAULT_SIZE_CAP};

#[test]
fn sparse_snapshot_keeps_the_out_of_cone_tree_and_preserves_the_staged_index_and_all_files() {
    let f = Fixture::new(&[("keep/edited", b"base kept\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    assert_eq!(read_file(&f, "outside/hidden"), None);
    let staged = tree_of(&f, &[
        ("keep/edited", b"staged version\n"), ("outside/hidden", b"hidden original\n"), ("root.txt", b"base\n"),
    ]);
    f.git.set_index(&f.top, &staged).unwrap();
    write(&f, "keep/edited", b"unstaged version\n");
    write(&f, "keep/new", b"untracked version\n");
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert_eq!(tree_names(&f, &saved.tree), ["keep/edited", "keep/new", "outside/hidden", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "keep/edited"), b"unstaged version\n");
    assert_eq!(blob(&f, &saved.tree, "keep/new"), b"untracked version\n");
    assert_eq!(blob(&f, &saved.tree, "outside/hidden"), b"hidden original\n");
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"base\n");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), staged);
    assert_eq!(read_file(&f, "keep/edited"), Some(b"unstaged version\n".to_vec()));
    assert_eq!(read_file(&f, "keep/new"), Some(b"untracked version\n".to_vec()));
    assert_eq!(read_file(&f, "outside/hidden"), None);
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(read_ref(&f, &f.refname), Some(saved.commit));
    assert_eq!(op_records(&f).len(), 2);
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), staged);
    assert_eq!(read_file(&f, "outside/hidden"), None);
}

#[test]
fn build_outputs_and_caller_excludes_stay_out_but_similar_names_are_saved() {
    let f = Fixture::new(&[]);
    let excluded = ["target/root", "node_modules/root", ".build/root", "private/secret"];
    for name in excluded {
        write(&f, name, b"must stay out\n");
    }
    let kept = ["targetish/kept", "pkg/source", "node_modules.txt"];
    for name in kept {
        write(&f, name, b"must be saved\n");
    }
    let index_before = f.git.index_tree(&f.top).unwrap();
    let excludes = ["private".to_owned()];
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &excludes, DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert!(saved.refused.is_empty());
    assert_eq!(tree_names(&f, &saved.tree), ["node_modules.txt", "pkg/source", "root.txt", "targetish/kept"]);
    for name in kept {
        assert_eq!(blob(&f, &saved.tree, name), b"must be saved\n");
    }
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
    for name in excluded {
        assert_eq!(read_file(&f, name), Some(b"must stay out\n".to_vec()), "{name}");
    }
    let records_before = op_records(&f);
    for name in excluded {
        write(&f, name, b"still excluded after changing\n");
    }
    assert!(folder_saved_state(f.git, &*f.files, &f.target, &excludes, DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(op_records(&f), records_before);
}

fn merged_sparse_folder(conflict: bool) -> (Fixture, Oid) {
    let f = Fixture::new(&[
        ("keep/base", b"in cone\n"),
        ("outside/hidden", b"hidden original\n"),
        ("outside/conflict", b"conflict base\n"),
    ]);
    let request_conflict: &[u8] = if conflict { b"request conflict\n" } else { b"conflict base\n" };
    let side_conflict: &[u8] = if conflict { b"side conflict\n" } else { b"conflict base\n" };
    let resolved: &[u8] = if conflict { b"resolved\n" } else { b"conflict base\n" };
    let request_tree = tree_of(&f, &[
        ("keep/base", b"request edit\n"), ("outside/hidden", b"hidden original\n"),
        ("outside/conflict", request_conflict), ("root.txt", b"base\n"),
    ]);
    let side_tree = tree_of(&f, &[
        ("keep/base", b"in cone\n"), ("outside/hidden", b"hidden merged\n"), ("outside/new", b"side new\n"),
        ("outside/conflict", side_conflict), ("root.txt", b"base\n"),
    ]);
    let merge_tree = tree_of(&f, &[
        ("keep/base", b"request edit\n"), ("outside/hidden", b"hidden merged\n"), ("outside/new", b"side new\n"),
        ("outside/conflict", resolved), ("root.txt", b"base\n"),
    ]);
    let request = f.git.commit_tree(&request_tree, std::slice::from_ref(&f.head), "Request changes", None, None).unwrap();
    let side = f.git.commit_tree(&side_tree, std::slice::from_ref(&f.head), "Side changes", None, None).unwrap();
    let merge = f.git.commit_tree(&merge_tree, &[request, side], "Merge side", None, None).unwrap();
    set_ref(f.git, "refs/heads/main", Some(&f.head), &merge);
    f.git.worktree_fill(&f.top).unwrap();
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    assert_eq!(read_file(&f, "outside/hidden"), None);
    write(&f, "keep/base", b"in cone after merge\n");
    (f, merge)
}

fn assert_merge_tree_kept(f: &Fixture, tree: &Oid, conflict: bool) {
    let row = format!("conflict={conflict}");
    assert_eq!(tree_names(f, tree), ["keep/base", "outside/conflict", "outside/hidden", "outside/new", "root.txt"], "{row}");
    assert_eq!(blob(f, tree, "outside/hidden"), b"hidden merged\n", "{row}");
    assert_eq!(blob(f, tree, "outside/new"), b"side new\n", "{row}");
    let expected: &[u8] = if conflict { b"resolved\n" } else { b"conflict base\n" };
    assert_eq!(blob(f, tree, "outside/conflict"), expected, "{row}");
    assert_eq!(blob(f, tree, "keep/base"), b"in cone after merge\n", "{row}");
    assert_eq!(blob(f, tree, "root.txt"), b"base\n", "{row}");
}

#[test]
fn save_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (f, merge) = merged_sparse_folder(conflict);
        let saved = save(f.git, &f.log, &*f.files, &f.target, "Save after merge", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
        assert!(saved.written, "conflict={conflict}");
        assert_eq!(f.git.commit_info(&saved.commit).unwrap().parents, vec![merge.clone()], "conflict={conflict}");
        assert_eq!(
            saved.saved,
            vec![SavedPath { path: "keep/base".into(), change: SavedChange::Modified }],
            "conflict={conflict}"
        );
        assert_merge_tree_kept(&f, &saved.tree, conflict);
    }
}

#[test]
fn snapshot_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (f, merge) = merged_sparse_folder(conflict);
        let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        assert!(saved.written, "conflict={conflict}");
        assert_eq!(f.git.commit_info(&saved.commit).unwrap().parents, vec![merge], "conflict={conflict}");
        assert_merge_tree_kept(&f, &saved.tree, conflict);
    }
}

#[test]
fn commit_paths_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (f, merge) = merged_sparse_folder(conflict);
        let outcome = commit_paths(f.git, &*f.files, &merge, &[PathBuf::from("keep/base")], "Commit after merge").unwrap();
        let CommitPathsOutcome::Committed { tree, .. } = outcome else { panic!("a changed path must commit: conflict={conflict}") };
        assert_merge_tree_kept(&f, &tree, conflict);
    }
}

#[test]
fn an_existing_out_of_cone_path_edited_on_disk_keeps_its_head_content_in_the_snapshot() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    write(&f, "outside/hidden", b"edited on disk\n");
    let saved = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert_eq!(tree_names(&f, &saved.tree), ["keep/base", "outside/hidden", "root.txt"]);
    assert_eq!(blob(&f, &saved.tree, "outside/hidden"), b"hidden original\n");
    assert_eq!(read_file(&f, "outside/hidden"), Some(b"edited on disk\n".to_vec()));
}

#[test]
fn commit_paths_keeps_the_base_bytes_of_a_named_out_of_cone_path_edited_on_disk() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    write(&f, "outside/hidden", b"edited on disk\n");
    let index = f.git.index_tree(&f.top).unwrap();
    let outcome = commit_paths(f.git, &*f.files, &f.head, &["outside/hidden".into()], "Edited outside the cone").unwrap();
    assert_eq!(outcome, CommitPathsOutcome::Same);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index);
    assert_eq!(read_file(&f, "outside/hidden"), Some(b"edited on disk\n".to_vec()));
}
