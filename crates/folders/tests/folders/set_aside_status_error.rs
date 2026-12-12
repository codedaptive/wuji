// codechi:test zit
//! A status failure during deferred teardown identifies the folder in the git error.
use super::maintenance_support::{caller, Removal, ACTOR};
use super::set_aside_support::{set_aside_files, siblings};
use folders::FolderError;
use std::fs;

#[test]
fn set_aside_status_error_names_the_folder() {
    let m = Removal::new();
    fs::write(m.git_dir.join("index"), b"not a git index\n").unwrap();
    let error = caller(&m.f.git, &m.f.common, || folders::remove_every_folder(
        &m.f.git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap_err();
    let FolderError::Git(error) = error else { panic!("expected git error: {error:?}") };
    let folder = m.folder.to_str().unwrap();
    assert_eq!(&error.args[..2], &["-C", folder]);
    assert_eq!(error.args.iter().filter(|arg| arg.as_str() == folder).count(), 1);
    assert!(m.folder.is_dir());
    assert!(siblings(&m.folder).is_empty());
    assert!(set_aside_files(&m.f.common).is_empty());
}
