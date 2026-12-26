// codechi:test zut
use crate::GitError;
use std::path::Path;

#[test]
fn no_folder_is_the_no_folder_refusal() {
    assert_eq!(
        GitError::no_folder(Path::new("/tmp/gone")),
        GitError { args: vec![], code: None, stderr: "no folder at /tmp/gone".into() },
    );
}
