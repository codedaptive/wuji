// codechi:test zit
use super::maintenance_support::{caller, Removal, ACTOR};
use super::set_aside::is_folder;
use super::set_aside_support::{set_aside_files, siblings};
use crate::support::folder_log;
use folders::FolderError;
use wuji_types::GitError;

#[test]
fn set_aside_status_error_returns_git_and_leaves_the_folder() {
    let m = Removal::new();
    let refusal = GitError::refusal(vec![], "status failed");
    m.f.git.fail_once("status_paths", refusal.clone());
    let error = caller(&m.f, || folders::remove_every_folder(
        m.f.git, folder_log!(m.f), &*m.f.files, ACTOR, crate::FOLDERS_WAIT)).unwrap_err();
    let FolderError::Git(error) = error else { panic!("expected git error: {error:?}") };
    assert_eq!(error, refusal);
    assert!(is_folder(&m.f, &m.folder));
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}
