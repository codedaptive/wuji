use crate::support::Fixture;
use folders::{folder_presence, Presence};
use std::fs;

#[cfg(unix)]
#[test]
fn presence_distinguishes_present_gone_and_unreachable_volumes() {
    use folders::GoneEvidence;
    use std::os::unix::fs::MetadataExt;

    for case in ["present", "gone", "other-volume", "no-volume"] {
        let f = Fixture::new();
        let root = f.repo.path.join("folder");
        fs::create_dir(&root).unwrap();
        let volume = fs::symlink_metadata(&root).unwrap().dev();
        if case != "present" { fs::rename(&root, f.repo.path.join("moved")).unwrap(); }
        let recorded = match case {
            "other-volume" => Some(volume.checked_add(1).unwrap()),
            "no-volume" => None,
            _ => Some(volume),
        };
        let actual = folder_presence(&root, recorded);
        match case {
            "present" => assert_eq!(actual, Presence::Present),
            "gone" => assert_eq!(actual, Presence::Gone { evidence: GoneEvidence {
                record_volume: volume, ancestor: root.parent().unwrap().to_path_buf(), ancestor_volume: volume,
            }}),
            _ => assert!(matches!(actual, Presence::Unreachable { why } if !why.is_empty()), "{case}"),
        }
    }
}

#[cfg(unix)]
#[test]
fn presence_is_unreachable_when_parent_denies_access() {
    use super::maintenance_support::DenyAccess;
    use std::os::unix::fs::MetadataExt;

    let f = Fixture::new();
    let parent = f.repo.path.join("restricted-parent");
    fs::create_dir(&parent).unwrap();
    let root = parent.join("folder");
    fs::create_dir(&root).unwrap();
    let volume = fs::symlink_metadata(&root).unwrap().dev();
    let _guard = DenyAccess::new(&parent);
    assert_eq!(fs::symlink_metadata(&root).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    assert!(matches!(folder_presence(&root, Some(volume)), Presence::Unreachable { why } if !why.is_empty()));
}

#[cfg(not(unix))]
#[test]
fn presence_reports_present_folder() {
    let f = Fixture::new();
    let root = f.repo.path.join("folder");
    fs::create_dir(&root).unwrap();
    assert_eq!(folder_presence(&root, None), Presence::Present);
}
