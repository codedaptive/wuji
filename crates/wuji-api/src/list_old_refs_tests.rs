// codechi:test zut
use crate::refs_stand_in_tests::RefsStandIn;
use std::cell::RefCell;
use wuji_types::{GitError, Oid};

#[test]
fn list_old_refs() {
    let backup = Oid::parse(&"a".repeat(40)).unwrap();
    let main = Oid::parse(&"b".repeat(40)).unwrap();
    let old = Oid::parse(&"c".repeat(40)).unwrap();
    let error = GitError {
        args: vec!["for-each-ref".into()], code: Some(128), stderr: "listing failed".into(),
    };
    for (label, list_error, expected_asked, expected) in [
        (
            "both prefixes", None, vec!["refs/mortar/", "refs/mortar-backup/"],
            Ok(vec![
                (old.clone(), "refs/mortar/heads/topic".to_owned()),
                (backup.clone(), "refs/mortar-backup/heads/topic".to_owned()),
            ]),
        ),
        ("listing error", Some(error.clone()), vec!["refs/mortar/"], Err(error)),
    ] {
        let git = RefsStandIn {
            refs: vec![
                ("refs/mortar-backup/heads/topic".into(), backup.clone()),
                ("refs/heads/main".into(), main.clone()),
                ("refs/mortar/heads/topic".into(), old.clone()),
            ],
            read_error: None,
            list_error,
            format: Ok(true),
            asked: RefCell::default(),
        };
        let result = crate::list_old_refs(&git);
        assert_eq!(*git.asked.borrow(), expected_asked, "{label}");
        assert_eq!(result, expected, "{label}");
    }
}
