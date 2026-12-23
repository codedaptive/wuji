// codechi:test zut
use crate::{GitError, Oid, OplogError, RefMove};

#[test]
fn check_ref_names() {
    let new = Oid::parse(&"a".repeat(40)).unwrap();
    let error = GitError {
        args: vec!["check-ref-format".into(), "refs/a".into()],
        code: Some(128), stderr: "format check failed".into(),
    };
    #[derive(Debug)]
    enum Expected { Accepted, BadMove(&'static str), Git(GitError) }
    use Expected::*;
    for (names, answer, expected_calls, expected) in [
        (vec!["refs/a", "short"], Ok(true), vec![], BadMove("short")),
        (vec!["refs/a..b"], Ok(false), vec!["refs/a..b"], BadMove("refs/a..b")),
        (vec!["refs/a"], Err(error.clone()), vec!["refs/a"], Git(error)),
        (vec!["refs/b", "refs/a"], Ok(true), vec!["refs/b", "refs/a"], Accepted),
    ] {
        let moves: Vec<_> = names.iter().map(|&name| RefMove {
            refname: name.into(), old: None, new: new.clone(),
        }).collect();
        let mut calls = Vec::new();
        let result = super::check_ref_names(&moves, |name| {
            calls.push(name.to_owned());
            answer.clone()
        });
        assert_eq!(calls, expected_calls, "{names:?}");
        match (result, expected) {
            (Ok(()), Accepted) => (),
            (Err(OplogError::BadMove { refname, .. }), BadMove(want)) => assert_eq!(refname, want),
            (Err(OplogError::Git(actual)), Git(want)) => assert_eq!(actual, want),
            other => panic!("{names:?}: {other:?}"),
        }
    }
}
