// codechi:test zut
use crate::refs_stand_in_tests::RefsStandIn;
use std::cell::RefCell;
use wuji_types::{GitError, Oid, OplogError};

#[test]
fn read_ref_value() {
    let main = Oid::parse(&"a".repeat(40)).unwrap();
    let topic = Oid::parse(&"b".repeat(40)).unwrap();
    let error = GitError {
        args: vec!["show-ref".into()], code: Some(128), stderr: "read failed".into(),
    };
    for (label, read_error, refname, expected) in [
        ("held name", None, "refs/heads/topic", Ok(Some(topic.clone()))),
        ("absent name", None, "refs/heads/absent", Ok(None)),
        ("read error", Some(error.clone()), "refs/heads/main", Err(error)),
    ] {
        let git = RefsStandIn {
            refs: vec![
                ("refs/heads/main".into(), main.clone()),
                ("refs/heads/topic".into(), topic.clone()),
            ],
            read_error,
            list_error: None,
            format: Ok(true),
            asked: RefCell::default(),
        };
        let result = crate::read_ref_value(&git, refname);
        assert_eq!(*git.asked.borrow(), [refname], "{label}");
        match (result, expected) {
            (Ok(actual), Ok(want)) => assert_eq!(actual, want, "{label}"),
            (Err(OplogError::Git(actual)), Err(want)) => assert_eq!(actual, want, "{label}"),
            other => panic!("{label}: {other:?}"),
        }
    }
}
