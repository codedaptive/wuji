// codechi:test zut
use crate::refs_stand_in_tests::RefsStandIn;
use std::cell::RefCell;
use wuji_types::{GitError, OplogError};

#[test]
fn check_restore_ref_names() {
    let error = GitError {
        args: vec!["check-ref-format".into(), "refs/heads/main".into()],
        code: Some(128), stderr: "format check failed".into(),
    };
    #[derive(Debug)]
    enum Expected { Accepted, BadMove(&'static str), Git(GitError) }
    use Expected::*;
    for (label, names, format, expected_asked, expected) in [
        ("full name", vec!["refs/heads/main"], Ok(true), vec!["refs/heads/main"], Accepted),
        ("short name", vec!["refs/heads/main", "heads/topic"], Ok(true), vec![], BadMove("heads/topic")),
        ("NUL in name", vec!["refs/heads/nu\0l"], Ok(true), vec![], BadMove("refs/heads/nu\0l")),
        ("empty name", vec!["refs/heads/main", ""], Ok(true), vec![], BadMove("")),
        ("format refused", vec!["refs/heads/a..b"], Ok(false), vec!["refs/heads/a..b"], BadMove("refs/heads/a..b")),
        ("format error", vec!["refs/heads/main"], Err(error.clone()), vec!["refs/heads/main"], Git(error)),
    ] {
        let git = RefsStandIn {
            refs: Vec::new(), read_error: None, list_error: None, format, asked: RefCell::default(),
        };
        let refs: Vec<String> = names.into_iter().map(String::from).collect();
        let result = crate::check_restore_ref_names(&git, &refs);
        assert_eq!(*git.asked.borrow(), expected_asked, "{label}");
        match (result, expected) {
            (Ok(()), Accepted) => (),
            (Err(OplogError::BadMove { refname, .. }), BadMove(want)) => assert_eq!(refname, want, "{label}"),
            (Err(OplogError::Git(actual)), Git(want)) => assert_eq!(actual, want, "{label}"),
            other => panic!("{label}: {other:?}"),
        }
    }
}
