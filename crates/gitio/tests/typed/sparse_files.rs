// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use gitio::Git;
use std::{fs, path::Path};
use testkit::raw_git;
use wuji_types::StatusPaths;

#[derive(Debug, PartialEq, Eq)]
struct State {
    files: Vec<Option<Vec<u8>>>,
    index: String,
    status: StatusPaths,
    sparse: bool,
    paths: Vec<String>,
}

fn state(git: &Git, folder: &Path) -> State {
    State {
        files: ["top", "src/a", "src/deep/c", "src2/b", "other/d"].iter()
            .map(|path| match fs::read(folder.join(path)) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("{path}: {error}"),
            }).collect(),
        index: git.index_tree(folder).unwrap().as_str().to_owned(),
        status: git.status_paths(folder).unwrap(),
        sparse: git.is_sparse(folder).unwrap(),
        paths: git.sparse_list(folder).unwrap().iter()
            .map(|path| path.to_str().unwrap().to_owned()).collect(),
    }
}

#[test]
fn sparse_files() {
    crate::rows([("empty", 0), ("clean", 1), ("edited", 2)], |case| {
        let r = repo();
        let tree = tree(&r.git, &[
            ("top", b"top\n"), ("src/a", b"a\n"), ("src/deep/c", b"c\n"),
            ("src2/b", b"b\n"), ("other/d", b"d\n"),
        ]);
        let base = commit(&r.git, &tree, &[], "base\n");
        set_ref(&r.git, "refs/heads/main", &base);
        let linked = r.path.join("linked");
        r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
        assert_eq!(raw_git(&linked, &["ls-files"], &raw_opts()).stdout, b"");
        if case != 0 {
            r.git.worktree_fill(&linked).unwrap();
        }
        if case == 2 {
            fs::write(linked.join("src2/b"), b"edited\n").unwrap();
        }
        let first = r.git.sparse_set(&linked, &["src".into()]);
        let first_state = state(&r.git, &linked);
        let next = if case == 1 {
            let add = r.git.sparse_add(&linked, &["src2".into()]);
            let added = state(&r.git, &linked);
            let set = r.git.sparse_set(&linked, &["other".into()]);
            let replaced = state(&r.git, &linked);
            Some((add, added, set, replaced))
        } else {
            None
        };
        assert!(first.is_ok(), "{first:?}");
        let full = "d4587a91b62355a2ee49bb3e936d5df2a1d76330".to_owned();
        assert_eq!(tree.as_str(), full);
        let bytes = |s: &str| Some(s.as_bytes().to_vec());
        let status = |changed: Vec<&str>| StatusPaths {
            changed: changed.into_iter().map(Into::into).collect(),
            untracked: vec![], conflicted: vec![],
        };
        let expected = match case {
            0 | 1 => State {
                files: vec![bytes("top\n"), bytes("a\n"), bytes("c\n"), None, None], index: full.clone(),
                status: status(vec![]), sparse: true, paths: vec!["src".into()],
            },
            _ => State {
                files: vec![bytes("top\n"), bytes("a\n"), bytes("c\n"), bytes("edited\n"), None], index: full.clone(),
                status: status(vec!["src2/b"]), sparse: true, paths: vec!["src".into()],
            },
        };
        assert_eq!(first_state, expected);
        if let Some((add, added, set, replaced)) = next {
            assert!(add.is_ok(), "{add:?}");
            assert_eq!(added, State {
                files: vec![bytes("top\n"), bytes("a\n"), bytes("c\n"), bytes("b\n"), None],
                index: full.clone(), status: status(vec![]), sparse: true, paths: vec!["src".into(), "src2".into()],
            });
            assert!(set.is_ok(), "{set:?}");
            assert_eq!(replaced, State {
                files: vec![bytes("top\n"), None, None, None, bytes("d\n")],
                index: full, status: status(vec![]), sparse: true, paths: vec!["other".into()],
            });
        }
    });
}
