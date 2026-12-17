// codechi:test rit
use super::maintenance_support::*;
use folders::{folder_presence, FolderError};
#[cfg(unix)]
use folders::Presence;
use std::fs;

#[cfg(unix)]
#[test]
fn presence_distinguishes_present_gone_and_unreachable_volumes() {
    use std::os::unix::fs::MetadataExt;
    for case in ["present", "gone", "other-volume", "no-volume"] {
        let m = Removal::new();
        let volume = fs::symlink_metadata(&m.folder).unwrap().dev();
        let parent = fs::canonicalize(m.folder.parent().unwrap()).unwrap();
        let record = m.git_dir.join("wuji-folder.json");
        match case {
            "other-volume" => edit_volume(&record, volume, Some(volume.checked_add(1).unwrap())),
            "no-volume" => edit_volume(&record, volume, None),
            _ => {}
        }
        if case != "present" { fs::remove_dir_all(&m.folder).unwrap(); }
        let entry = worktree(&m.f.git, BRANCH);
        let actual = folder_presence(&m.f.git, &entry).unwrap();
        match (case, actual) {
            ("present", Presence::Present) => {}
            ("gone", Presence::Gone { evidence }) => {
                assert_eq!(evidence.record_volume, volume);
                assert_eq!(evidence.ancestor_volume, volume);
                assert_eq!(fs::canonicalize(evidence.ancestor).unwrap(), parent);
            }
            ("other-volume" | "no-volume", Presence::Unreachable { why }) => assert!(!why.is_empty()),
            (case, other) => panic!("{case}: {other:?}"),
        }
    }
}

#[cfg(unix)]
#[test]
fn presence_is_unreachable_when_parent_denies_access() {
    let f = crate::support::Fixture::new();
    let (parent, folder) = nested_request(&f);
    let entry = worktree(&f.git, BRANCH);
    let _guard = DenyAccess::new(&parent);
    assert_eq!(fs::symlink_metadata(&folder).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert!(matches!(folder_presence(&f.git, &entry), Ok(Presence::Unreachable { why }) if !why.is_empty()));
}

#[test]
fn presence_refuses_worktrees_without_a_folder_record() {
    let m = Removal::new();
    fs::remove_file(m.git_dir.join("wuji-folder.json")).unwrap();
    let entries = m.f.git.worktree_list().unwrap();
    for entry in [entries.iter().find(|w| w.admin_dir.is_none()).unwrap(), entries.iter().find(|w| w.branch.as_deref() == Some(BRANCH)).unwrap()] {
        assert!(matches!(folder_presence(&m.f.git, entry), Err(FolderError::NotAFolder { path, reason }) if path == entry.path && !reason.is_empty()));
    }
}
