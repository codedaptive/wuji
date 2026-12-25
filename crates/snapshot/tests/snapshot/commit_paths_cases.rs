// codechi:test zit
use crate::support::{blob, commit, op_records, read_file, remove, set_ref, tree_names, tree_of, write, Fixture};
use snapshot::commit_paths;
use std::path::Path;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{CommitPathsOutcome::{Committed, Same}, GitError};

#[test]
fn commit_paths_added_changed_deleted_and_explicit_excluded_files() {
    let f = Fixture::new(&[("changed.txt", b"old\n"), ("deleted.txt", b"gone\n")]);
    write(&f, "added.txt", b"added\n");
    write(&f, "changed.txt", b"changed\n");
    remove(&f, "deleted.txt");
    write(&f, "target/named.txt", b"included build output\n");
    let large = vec![b'x'; 5 * 1024 * 1024 + 1];
    write(&f, "large.bin", &large);
    write(&f, "unnamed.txt", b"not selected\n");
    let paths = [
        "added.txt".into(), "changed.txt".into(), "deleted.txt".into(),
        Path::new("target").join("named.txt"), "large.bin".into(),
    ];
    let Committed { commit, tree } = commit_paths(f.git, &*f.files, &f.head, &paths, "Named paths\n").unwrap()
    else { panic!("changed paths must commit") };
    let info = f.git.commit_info(&commit).unwrap();
    assert_eq!(info.message, "Named paths\n");
    assert_eq!(info.tree, tree);
    assert_eq!(tree_names(&f, &tree), ["added.txt", "changed.txt", "large.bin", "root.txt", "target/named.txt"]);
    assert_eq!(blob(&f, &tree, "added.txt"), b"added\n");
    assert_eq!(blob(&f, &tree, "changed.txt"), b"changed\n");
    assert_eq!(blob(&f, &tree, "target/named.txt"), b"included build output\n");
    assert_eq!(blob(&f, &tree, "large.bin"), large);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), tree);
}

#[test]
fn commit_paths_named_new_file_outside_cone_is_committed_and_kept() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    f.git.sparse_set(&f.top, &["keep".into()]).unwrap();
    write(&f, "outside/new", b"outside work\n");
    let Committed { tree, .. } = commit_paths(f.git, &*f.files, &f.head, &["outside/new".into()], "Outside").unwrap()
    else { panic!("new path must commit") };
    assert_eq!(blob(&f, &tree, "outside/new"), b"outside work\n");
    assert_eq!(blob(&f, &tree, "outside/hidden"), b"hidden original\n");
    assert_eq!(blob(&f, &f.git.index_tree(&f.top).unwrap(), "outside/new"), b"outside work\n");
    assert_eq!(read_file(&f, "outside/new"), Some(b"outside work\n".to_vec()));
    assert_eq!(read_file(&f, "outside/hidden"), None);
    assert_eq!(read_file(&f, "keep/base"), Some(b"in cone\n".to_vec()));
}

#[test]
fn commit_paths_uses_the_supplied_parent_not_head() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"new head\n");
    let head = commit(&f, "Advance HEAD");
    write(&f, "named", b"selected\n");
    let Committed { commit, tree } = commit_paths(f.git, &*f.files, &f.head, &["named".into()], "Selected").unwrap()
    else { panic!("new path must commit") };
    assert_eq!(f.git.commit_info(&commit).unwrap().parents, [f.head.clone()]);
    assert_eq!(blob(&f, &tree, "root.txt"), b"base\n");
    assert_eq!(blob(&f, &tree, "named"), b"selected\n");
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(head));
}

#[test]
fn commit_paths_preserves_unnamed_worktree_and_index_edits() {
    let f = Fixture::new(&[("staged", b"parent staged"), ("unstaged", b"parent unstaged")]);
    let staged = tree_of(&f, &[("root.txt", b"base\n"), ("staged", b"index"), ("unstaged", b"parent unstaged")]);
    f.git.set_index(&f.top, &staged).unwrap();
    write(&f, "staged", b"working copy");
    write(&f, "unstaged", b"worktree only");
    write(&f, "root.txt", b"named");
    let Committed { tree, .. } = commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Only named").unwrap()
    else { panic!("changed path must commit") };
    let index = f.git.index_tree(&f.top).unwrap();
    for (path, parent, expected_index, disk) in [
        ("staged", "parent staged", "index", "working copy"),
        ("unstaged", "parent unstaged", "parent unstaged", "worktree only"),
        ("root.txt", "named", "named", "named"),
    ] {
        assert_eq!(blob(&f, &tree, path), parent.as_bytes(), "{path}");
        assert_eq!(blob(&f, &index, path), expected_index.as_bytes(), "{path}");
        assert_eq!(read_file(&f, path).unwrap(), disk.as_bytes(), "{path}");
    }
}

#[test]
fn commit_paths_same_leaves_the_staged_index_and_skips_commit() {
    let f = Fixture::new(&[]);
    let staged = tree_of(&f, &[("root.txt", b"staged only")]);
    f.git.set_index(&f.top, &staged).unwrap();
    f.git.fail_once("commit_with_hooks", GitError::refusal(vec![], "unexpected commit"));
    assert_eq!(commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "No change").unwrap(), Same);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), staged);
}

#[test]
fn commit_paths_moves_no_refs_and_writes_no_oplog_entry() {
    for (bytes, changed) in [(b"base\n", false), (b"edit\n", true)] {
        let f = Fixture::new(&[]);
        set_ref(f.git, &f.refname, None, &f.head);
        write(&f, "root.txt", bytes);
        let refs = f.git.list_refs("refs/").unwrap();
        let result = commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Objects only").unwrap();
        assert_eq!(matches!(result, Committed { .. }), changed);
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "changed={changed}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "changed={changed}");
        assert!(op_records(&f).is_empty(), "changed={changed}");
    }
}
