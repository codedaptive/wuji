// codechi:test zut
use crate::GitError;
use std::path::Path;

#[test]
fn is_no_folder_names_the_folder_of_the_no_folder_refusal() {
    let cases = [
        (
            "constructor round trip",
            GitError::no_folder(Path::new("/tmp/gone")),
            Some(Path::new("/tmp/gone")),
        ),
        (
            "missing folder",
            GitError { args: vec![], code: None, stderr: "no folder at /tmp/gone".into() },
            Some(Path::new("/tmp/gone")),
        ),
        (
            "trailing newline",
            GitError { args: vec![], code: None, stderr: "no folder at x\n".into() },
            Some(Path::new("x\n")),
        ),
        (
            "empty folder",
            GitError { args: vec![], code: None, stderr: "no folder at ".into() },
            Some(Path::new("")),
        ),
        (
            "coded error",
            GitError { args: vec![], code: Some(128), stderr: "no folder at /tmp/gone".into() },
            None,
        ),
        (
            "arguments present",
            GitError {
                args: vec!["-C".into(), "/tmp/gone".into()],
                code: None,
                stderr: "no folder at /tmp/gone".into(),
            },
            None,
        ),
        (
            "other stderr",
            GitError { args: vec![], code: None, stderr: "fatal: not a git repository".into() },
            None,
        ),
        (
            "incomplete prefix",
            GitError { args: vec![], code: None, stderr: "no folder".into() },
            None,
        ),
        (
            "empty stderr",
            GitError { args: vec![], code: None, stderr: "".into() },
            None,
        ),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_no_folder(), expected, "{name}");
    }
}
