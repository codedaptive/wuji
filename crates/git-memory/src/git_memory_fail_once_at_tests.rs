// codechi:test zut
use crate::test_files::TestFiles;
use std::path::Path;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::{GitError, IndexTreeError};

#[test]
fn fail_once_at() {
    type Row<'a> = (&'a str, &'a str, Option<&'a str>, bool, &'a [(&'a str, &'a str)]);
    let rows: [Row<'_>; 6] = [
        ("head at a spares b and is not consumed by it", "head", Some("a"), false,
            &[("b", "ok"), ("a", "at"), ("a", "ok")]),
        ("status_paths at a spares b and is not consumed by it", "status_paths", Some("a"), false,
            &[("b", "ok"), ("a", "at"), ("a", "ok")]),
        ("index_tree at a answers IndexTreeError::Git", "index_tree", Some("a"), false,
            &[("b", "ok"), ("a", "at"), ("a", "ok")]),
        ("plain fail_once fires on any path", "head", None, true,
            &[("b", "plain"), ("a", "ok")]),
        ("plain fires first, then the path entry on its path", "status_paths", Some("a"), true,
            &[("b", "plain"), ("b", "ok"), ("a", "at"), ("a", "ok")]),
        ("another method on the path is unaffected", "head", Some("a"), false,
            &[("a", "ok-index_tree"), ("a", "at"), ("a", "ok")]),
    ];
    for (case, method, at, plain, steps) in rows {
        let (git, _) = TestFiles::repo();
        let blob = git.write_blob(b"body").unwrap();
        let tree = git.tree_of_files(&[("f".into(), blob)]).unwrap();
        let commit = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        for name in ["a", "b"] {
            git.worktree_add(Path::new(name), &commit, None).unwrap();
        }
        let at_error = GitError::refusal(vec![], format!("{method} at failed"));
        let plain_error = GitError::refusal(vec![], format!("{method} plain failed"));
        if let Some(name) = at {
            git.fail_once_at(method, git.repo().join(name), at_error.clone());
        }
        if plain {
            git.fail_once(method, plain_error.clone());
        }
        for (n, (name, expected)) in steps.iter().enumerate() {
            let path = git.repo().join(name);
            let call = if let Some(other) = expected.strip_prefix("ok-") { other } else { method };
            let got: Result<(), GitError> = match call {
                "head" => git.head(&path).map(drop),
                "status_paths" => git.status_paths(&path).map(drop),
                _ => git.index_tree(&path).map(drop).map_err(|e| match e {
                    IndexTreeError::Git(error) => error,
                    other => GitError::refusal(vec![], format!("{other:?}")),
                }),
            };
            let want = match *expected {
                "at" => Err(at_error.clone()),
                "plain" => Err(plain_error.clone()),
                _ => Ok(()),
            };
            assert_eq!(got, want, "{case}: step {n} {call} on {name}");
        }
    }
}
