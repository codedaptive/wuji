// codechi:test zit
use super::attempt_support::{trysnap_ref, try_ref, Attempts};
use super::maintenance_support::edit_volume;
use folders::record::record_path;
use wuji_types::{FolderError, RemakeStopped};
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};

#[test]
fn remake_refuses_an_orphan_on_an_unmounted_volume_without_changes() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    let folder = a.folder(1);
    let volume = a.f.files.volume_of(&folder).unwrap();
    let record = record_path(&a.f.git.git_dir(&folder).unwrap());
    edit_volume(&a.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    a.f.files.remove_tree(&folder).unwrap();
    let before = a.state();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::FolderUnreachable { path, why } }) => {
            assert!(remade.is_empty());
            assert_eq!(path, folder);
            assert!(!why.is_empty());
        }
        other => panic!("expected FolderUnreachable, got {other:?}"),
    }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), Some(snap));
    assert_eq!(a.state(), before);
}

#[test]
fn an_orphan_with_a_trysnap_but_no_folder_record_is_not_a_folder_naming_it_with_nothing_changed() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    let folder = a.folder(1);
    assert!(a.f.files.remove_file(&record_path(&a.f.git.git_dir(&folder).unwrap())).unwrap());
    let before = a.state();
    let index = a.f.git.index_tree(&folder).unwrap();
    let status = a.f.git.status_paths(&folder).unwrap();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::NotAFolder { path, .. } }) => {
            assert!(remade.is_empty());
            assert_eq!(path, folder);
        }
        other => panic!("expected NotAFolder, got {other:?}"),
    }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), Some(snap));
    assert_eq!(a.state(), before);
    assert_eq!(a.f.git.index_tree(&folder).unwrap(), index);
    assert_eq!(a.f.git.status_paths(&folder).unwrap(), status);
}
