// codechi:test zit
use crate::in_folder::in_folder;
use ccvcslib::VcsError;
use testkit::TestRepo;

#[test]
fn in_folder_answers_no_folder_when_the_folder_goes_during_the_run() {
    let repo = TestRepo::new().unwrap();
    let folder = repo.path.join("vanishing");
    std::fs::create_dir(&folder).unwrap();
    let error = in_folder(&folder, || {
        std::fs::remove_dir(&folder).unwrap();
        Err::<(), _>(VcsError::NotAWorkingCopy)
    }).unwrap_err();
    assert_eq!(error.is_no_folder(), Some(folder.as_path()));
    repo.close().unwrap();
}
