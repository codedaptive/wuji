// codechi:test zit
use super::maintenance_support::{Removal, BRANCH};
use folders::folder_presence;
use wuji_types::FolderError;
use wuji_api::{FileSystem, GitFolder};

#[test]
fn presence_refuses_worktrees_without_a_folder_record() {
    let m = Removal::new();
    m.f.files.remove_file(&m.git_dir.join("wuji-folder.json")).unwrap();
    let entries = m.f.git.worktree_list().unwrap();
    for entry in [entries.iter().find(|w| w.admin_dir.is_none()).unwrap(), entries.iter().find(|w| w.branch.as_deref() == Some(BRANCH)).unwrap()] {
        assert!(matches!(folder_presence(m.f.git, &*m.f.files, entry), Err(FolderError::NotAFolder { path, reason }) if path == entry.path && !reason.is_empty()));
    }
}
