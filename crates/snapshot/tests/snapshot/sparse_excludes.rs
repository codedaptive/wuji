// codechi:test rit
use crate::support::{blob, run, run_with_input, tree_names, write, Fixture};
use snapshot::{folder_saved_state, snapshot_folder, DEFAULT_SIZE_CAP};
use std::{fs, path::{Path, PathBuf}};

#[test]
fn sparse_snapshot_keeps_out_of_cone_tree_and_preserves_staged_index_and_all_files() {
    // Joins snapshot_folder -> gitio worktree_add/sparse_set/snapshot_tree_excluding -> oplog ref/log in the common
    // store.
    let f = Fixture::new(&[("keep/edited", b"base kept\n"), ("outside/hidden", b"hidden original\n")]);
    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, None).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    assert!(!folder.join("outside").exists());
    write(&folder, "keep/edited", b"staged version\n");
    run(&git, &["add", "keep/edited"]);
    write(&folder, "keep/edited", b"unstaged version\n");
    write(&folder, "keep/new", b"untracked version\n");
    let index_path = run(&git, &["rev-parse", "--path-format=absolute", "--git-path", "index"]);
    let index_path = PathBuf::from(std::str::from_utf8(&index_path).unwrap().trim_end());
    let index_before = fs::read(&index_path).unwrap();
    let stage_before = run(&git, &["ls-files", "--stage"]);
    let files_before = files(&folder);
    let saved = snapshot_folder(&folder, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert_eq!(tree_names(&git, &saved.tree), ["keep/edited", "keep/new", "outside/hidden", "root.txt"]);
    assert_eq!(blob(&git, &saved.tree, "keep/edited"), b"unstaged version\n");
    assert_eq!(blob(&git, &saved.tree, "keep/new"), b"untracked version\n");
    assert_eq!(blob(&git, &saved.tree, "outside/hidden"), b"hidden original\n");
    assert_eq!(blob(&git, &saved.tree, "root.txt"), b"base\n");
    assert_eq!(fs::read(&index_path).unwrap(), index_before);
    assert_eq!(run(&git, &["ls-files", "--stage"]), stage_before);
    assert_eq!(files(&folder), files_before);
    assert!(!folder.join("outside").exists());
    assert_eq!(git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(git.read_ref(&f.refname).unwrap(), Some(saved.commit.clone()));
    assert_eq!(f.git.read_ref(&f.refname).unwrap(), Some(saved.commit));
    assert_eq!(oplog::read_op_log(&f.common).unwrap().records.len(), 2);
    assert!(folder_saved_state(&folder, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(fs::read(&index_path).unwrap(), index_before);
    assert_eq!(files(&folder), files_before);
}

#[test]
fn ignored_build_outputs_and_caller_excludes_stay_out_but_similar_names_are_saved() {
    // Joins folder_excludes (via snapshot_folder/folder_saved_state) -> gitio's real folder-name/gitignore tree -> oplog.
    let f = Fixture::new(&[(".gitignore", b"ignored/\n*.ignored\n")]);
    let excluded = [
        "ignored/secret", "file.ignored", "target/root", "pkg/target/nested",
        "node_modules/root", "pkg/node_modules/nested", ".build/root", "pkg/.build/nested", "private/secret",
    ];
    for name in excluded { write(&f.repo.path, name, b"must stay out\n"); }
    for name in ["targetish/kept", "pkg/source", "node_modules.txt"] {
        write(&f.repo.path, name, b"must be saved\n");
    }
    let files_before = files_except_git(&f.repo.path);
    let index_before = fs::read(f.common.join("index")).unwrap();
    let excludes = ["private".into()];
    let saved = snapshot_folder(&f.repo.path, &f.target, &excludes, DEFAULT_SIZE_CAP).unwrap();
    assert!(saved.written);
    assert!(saved.refused.is_empty());
    assert_eq!(tree_names(&f.git, &saved.tree), [".gitignore", "node_modules.txt", "pkg/source", "root.txt", "targetish/kept"]);
    for name in ["targetish/kept", "pkg/source", "node_modules.txt"] {
        assert_eq!(blob(&f.git, &saved.tree, name), b"must be saved\n");
    }
    for name in excluded {
        assert!(!run_with_input(&f.git, &["show", &format!("{}:{name}", saved.tree)], b"").status.success());
    }
    assert_eq!(fs::read(f.common.join("index")).unwrap(), index_before);
    assert_eq!(files_except_git(&f.repo.path), files_before);
    let log_before = fs::read(oplog::oplog_path(&f.common)).unwrap();
    for name in excluded { write(&f.repo.path, name, b"still excluded after changing\n"); }
    assert!(
        folder_saved_state(&f.repo.path, &f.target, &excludes, DEFAULT_SIZE_CAP)
            .unwrap()
            .saved
    );
    assert_eq!(fs::read(oplog::oplog_path(&f.common)).unwrap(), log_before);
}

fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    collect(folder, folder, false)
}

fn files_except_git(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    collect(folder, folder, true)
}

fn collect(root: &Path, folder: &Path, omit_git: bool) -> Vec<(PathBuf, Vec<u8>)> {
    let mut result = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if omit_git && path == root.join(".git") { continue; }
        if path.is_dir() { result.extend(collect(root, &path, omit_git)); }
        else { result.push((path.strip_prefix(root).unwrap().to_owned(), fs::read(path).unwrap())); }
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}

fn merged_sparse_folder(conflict: bool) -> (Fixture, PathBuf, gitio::Git, gitio::Oid) {
    let f = Fixture::new(&[
        ("keep/base", b"in cone\n"),
        ("outside/hidden", b"hidden original\n"),
        ("outside/conflict", b"conflict base\n"),
    ]);
    run(&f.git, &["checkout", "-q", "-b", "side"]);
    write(&f.repo.path, "outside/hidden", b"hidden merged\n");
    write(&f.repo.path, "outside/new", b"side new\n");
    if conflict { write(&f.repo.path, "outside/conflict", b"side conflict\n"); }
    run(&f.git, &["add", "outside"]);
    run(&f.git, &["commit", "-m", "Side changes"]);
    run(&f.git, &["checkout", "-q", "main"]);

    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, Some("request-branch")).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    write(&folder, "keep/base", b"request edit\n");
    run(&git, &["add", "keep/base"]);
    if conflict {
        write(&folder, "outside/conflict", b"request conflict\n");
        run(&git, &["add", "--sparse", "outside/conflict"]);
    }
    run(&git, &["commit", "-m", "Request changes"]);
    let merge = run_with_input(&git, &["merge", "--no-ff", "-m", "Merge side", "side"], b"");
    assert_eq!(merge.status.success(), !conflict, "conflict={conflict}: {}", String::from_utf8_lossy(&merge.stderr));
    if conflict {
        write(&folder, "outside/conflict", b"resolved\n");
        run(&git, &["add", "--sparse", "outside/conflict"]);
        run(&git, &["commit", "--no-edit"]);
    }
    let merge = git.rev_parse("HEAD").unwrap().unwrap();
    assert_eq!(git.commit_info(&merge).unwrap().parents.len(), 2, "conflict={conflict}");
    (f, folder, git, merge)
}

fn assert_merge_tree_kept(git: &gitio::Git, merge: &gitio::Oid, tree: &gitio::Oid, conflict: bool) {
    let merge_tree = git.commit_info(merge).unwrap().tree;
    assert_eq!(
        run(git, &["ls-tree", "-r", tree.as_str(), "--", "outside"]),
        run(git, &["ls-tree", "-r", merge_tree.as_str(), "--", "outside"]),
        "conflict={conflict}"
    );
    assert_eq!(tree_names(git, tree), ["keep/base", "outside/conflict", "outside/hidden", "outside/new", "root.txt"], "conflict={conflict}");
    assert_eq!(blob(git, tree, "outside/hidden"), b"hidden merged\n", "conflict={conflict}");
    assert_eq!(blob(git, tree, "outside/new"), b"side new\n", "conflict={conflict}");
    let expected: &[u8] = if conflict { b"resolved\n" } else { b"conflict base\n" };
    assert_eq!(blob(git, tree, "outside/conflict"), expected, "conflict={conflict}");
    assert_eq!(blob(git, tree, "keep/base"), b"in cone after merge\n", "conflict={conflict}");
}

#[test]
fn save_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (f, folder, git, merge) = merged_sparse_folder(conflict);
        write(&folder, "keep/base", b"in cone after merge\n");
        let saved = snapshot::save(&folder, &f.target, "Save after merge", &[], DEFAULT_SIZE_CAP, &snapshot::SaveRule::default()).unwrap();
        assert!(saved.written, "conflict={conflict}");
        assert_eq!(git.commit_info(&saved.commit).unwrap().parents, vec![merge.clone()], "conflict={conflict}");
        assert_eq!(saved.saved, vec![snapshot::SavedPath { path: "keep/base".into(), change: snapshot::SavedChange::Modified }], "conflict={conflict}");
        assert_merge_tree_kept(&git, &merge, &saved.tree, conflict);
    }
}

#[test]
fn snapshot_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (f, folder, git, merge) = merged_sparse_folder(conflict);
        write(&folder, "keep/base", b"in cone after merge\n");
        let saved = snapshot_folder(&folder, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
        assert!(saved.written, "conflict={conflict}");
        assert_merge_tree_kept(&git, &merge, &saved.tree, conflict);
    }
}

#[test]
fn commit_paths_after_a_merge_keeps_out_of_cone_paths_at_the_merge() {
    for conflict in [false, true] {
        let (_f, folder, git, merge) = merged_sparse_folder(conflict);
        write(&folder, "keep/base", b"in cone after merge\n");
        let tree = match snapshot::commit_paths(&folder, &merge, &[PathBuf::from("keep/base")], "Commit after merge").unwrap() {
            snapshot::CommitPathsOutcome::Committed { tree, .. } => tree,
            snapshot::CommitPathsOutcome::Same => panic!("changed path must produce a commit: conflict={conflict}"),
        };
        assert_merge_tree_kept(&git, &merge, &tree, conflict);
    }
}
