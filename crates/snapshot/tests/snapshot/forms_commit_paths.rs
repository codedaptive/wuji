// codechi:test rit
use crate::support::{blob, op_records, write, Fixture};
use snapshot::commit_paths;
use std::{io, path::Path};
use system_memory::Method;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{CommitPathsError as Error, CommitPathsFailure::Paths, CommitPathsOutcome, GitError, IndexTreeError, TreeWithPathsRefusal};

#[test]
fn commit_paths_refuses_outside_paths_before_git() {
    for name in ["/absolute", "inside/../x", "link/x"] {
        let f = Fixture::new(&[]);
        f.files.make_link(&f.top.join("inside"), &f.top.join("link"));
        f.git.fail_once("commit_info", GitError::refusal(vec![], "unexpected git read"));
        let index = f.git.index_tree(&f.top).unwrap();
        let paths = ["root.txt".into(), name.into()];
        match (name, commit_paths(f.git, &*f.files, &f.head, &paths, "Refused")) {
            ("/absolute", Err(Paths(Error::Absolute { path })))
            | ("inside/../x", Err(Paths(Error::ParentPart { path }))) => assert_eq!(path, Path::new(name)),
            ("link/x", Err(Paths(Error::ThroughSymlink { path, link }))) => {
                assert_eq!(path, Path::new("link/x"));
                assert_eq!(link, Path::new("link"));
            }
            (_, result) => panic!("{name}: {result:?}"),
        }
        assert_eq!(f.git.index_tree(&f.top).unwrap(), index, "{name}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{name}");
        assert!(op_records(&f).is_empty(), "{name}");
    }
}

#[test]
fn commit_paths_reports_an_unreadable_ancestor() {
    let f = Fixture::new(&[]);
    f.files.fail_once(Method::Entry, io::ErrorKind::PermissionDenied.into());
    let result = commit_paths(f.git, &*f.files, &f.head, &["dir/file".into()], "Unreadable");
    let Err(Paths(Error::Ancestor { path, error })) = result else { panic!("{result:?}") };
    assert_eq!(path, Path::new("dir/file"));
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn commit_paths_refuses_a_named_file_not_in_the_tree_without_a_commit() {
    let f = Fixture::new(&[]);
    write(&f, ".git/not-in-tree.txt", b"present but not added");
    write(&f, "root.txt", b"changed");
    let paths = ["root.txt".into(), ".git/not-in-tree.txt".into()];
    f.git.fail_once("commit_with_hooks", GitError::refusal(vec![], "unexpected commit"));
    let result = commit_paths(f.git, &*f.files, &f.head, &paths, "Not in the tree");
    let Err(Paths(Error::NotAdded { path })) = result else { panic!("{result:?}") };
    assert_eq!(path, Path::new(".git/not-in-tree.txt"));
    assert_eq!(f.git.index_tree(&f.top).unwrap(), f.git.tree_of(&f.head).unwrap());
}

#[test]
fn commit_paths_preserves_the_overlapping_paths_refusal() {
    for names in [["dir", "dir/file"], ["dir/file", "dir"]] {
        let f = Fixture::new(&[]);
        let paths = names.map(Into::into);
        let result = commit_paths(f.git, &*f.files, &f.head, &paths, "Overlap");
        let Err(Paths(Error::Paths(TreeWithPathsRefusal::Overlap { folder, inner }))) = result
        else { panic!("{names:?}: {result:?}") };
        assert_eq!(folder, Path::new("dir"), "{names:?}");
        assert_eq!(inner, Path::new("dir/file"), "{names:?}");
    }
}

#[test]
fn commit_paths_git_errors_leave_index_and_refs_unchanged() {
    for method in ["commit_info", "snapshot_tree_excluding", "tree_with_paths_answered", "tree_entry_typed", "commit_with_hooks"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"changed");
        let index = f.git.index_tree(&f.top).unwrap();
        let refs = f.git.list_refs("refs/").unwrap();
        f.git.fail_once(method, GitError::refusal(vec![], "failed"));
        let result = commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Failed");
        let Err(Paths(Error::Git(error))) = result else { panic!("{method}: {result:?}") };
        assert_eq!(error.stderr, "failed", "{method}");
        assert_eq!(f.git.index_tree(&f.top).unwrap(), index, "{method}");
        assert_eq!(f.git.list_refs("refs/").unwrap(), refs, "{method}");
    }
}

#[test]
fn commit_paths_index_not_set_names_the_written_commit() {
    for method in ["index_tree", "set_index"] {
        let f = Fixture::new(&[]);
        write(&f, "root.txt", b"committed");
        let index = f.git.index_tree(&f.top).unwrap();
        f.git.fail_once(method, GitError::refusal(vec![], "index unavailable"));
        let result = commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Written");
        let Err(Paths(Error::IndexNotSet { commit, error: IndexTreeError::Git(error) })) = result
        else { panic!("{method}: {result:?}") };
        assert_eq!(error.stderr, "index unavailable", "{method}");
        let info = f.git.commit_info(&commit).unwrap();
        assert_eq!(info.parents, [f.head.clone()], "{method}");
        assert_eq!(info.message, "Written", "{method}");
        assert_eq!(blob(&f, &info.tree, "root.txt"), b"committed", "{method}");
        assert_eq!(f.git.index_tree(&f.top).unwrap(), index, "{method}");
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()), "{method}");
        assert!(op_records(&f).is_empty(), "{method}");
    }
}

#[test]
fn commit_paths_stops_the_symlink_check_at_a_missing_ancestor() {
    for (row, not_found) in [("an absent ancestor", false), ("a not found answer", true)] {
        let f = Fixture::new(&[]);
        let index = f.git.index_tree(&f.top).unwrap();
        if not_found {
            f.files.fail_once(Method::Entry, io::ErrorKind::NotFound.into());
        }
        let result = commit_paths(f.git, &*f.files, &f.head, &["gone/dir/file".into()], "Missing ancestor");
        assert_eq!(result.unwrap(), CommitPathsOutcome::Same, "{row}");
        assert_eq!(f.git.index_tree(&f.top).unwrap(), index, "{row}");
        assert!(op_records(&f).is_empty(), "{row}");
    }
}

#[test]
fn commit_paths_repeats_after_a_failed_index_step_to_reapply_the_named_index_entries() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"committed");
    let index = f.git.index_tree(&f.top).unwrap();
    f.git.fail_once("set_index", GitError::refusal(vec![], "index unavailable"));
    let first = commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Written");
    assert!(matches!(first, Err(Paths(Error::IndexNotSet { .. }))), "{first:?}");
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index);
    let CommitPathsOutcome::Committed { tree, .. } =
        commit_paths(f.git, &*f.files, &f.head, &["root.txt".into()], "Written").unwrap()
    else {
        panic!("the repeat must commit again")
    };
    assert_eq!(blob(&f, &f.git.index_tree(&f.top).unwrap(), "root.txt"), b"committed");
    assert_eq!(blob(&f, &tree, "root.txt"), b"committed");
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
}

#[test]
fn commit_paths_refuses_every_named_path_before_reading_any() {
    let mut failures = Vec::new();
    for (row, names) in [
        ("absolute", ["dir/file", "/abs"]),
        ("parent part", ["dir/file", "other/../x"]),
    ] {
        let f = Fixture::new(&[]);
        f.files.fail_entry_at(f.top.join("dir"), io::ErrorKind::PermissionDenied);
        let result = commit_paths(f.git, &*f.files, &f.head, &names.map(Into::into), "Refused");
        match (row, &result) {
            ("absolute", Err(Paths(Error::Absolute { path }))) if path == Path::new("/abs") => {}
            ("parent part", Err(Paths(Error::ParentPart { path }))) if path == Path::new("other/../x") => {}
            _ => failures.push(format!("{row}: {result:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
