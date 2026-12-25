// codechi:test zit
use super::maintenance_support::{caller, edit_volume, Removal, ACTOR, BRANCH, SNAP};
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::record::record_path;
use folders::{disk, folder_unsaved, make_zone_folder_waiting};
use wuji_types::{FolderError, FolderKind, GitError, ListedRecord, Presence, SkipKind, UnsavedCounts, UnsavedOrSkipped};
use std::io::ErrorKind;
use system_memory::Method;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};

const NOW: u64 = 1_500_000_000;

#[test]
fn disk_sweep_figure_counts_refs_of_gone_and_unmounted_joined_folders() {
    for (unmounted, expected_reason, expected_deleted, refs_remain) in [
        (false, "the 2 refs a ref sweep deletes", vec![BRANCH.to_string(), SNAP.to_string()], false),
        (true, "the 0 refs a ref sweep deletes", vec![], true),
    ] {
        let m = Removal::new();
        m.snapshot();
        if unmounted {
            let volume = m.f.files.volume_of(&m.folder).unwrap();
            let record = record_path(&m.f.git.git_dir(&m.folder).unwrap());
            edit_volume(&m.f, &record, volume, Some(volume.checked_add(1).unwrap()));
        }
        m.f.files.remove_tree(&m.folder).unwrap();
        let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
        let reason = report.sweep.reason.as_deref().unwrap();
        assert!(reason.contains(expected_reason), "unmounted={unmounted}: {reason}");
        let skipped = report.skipped.iter().find(|skip| skip.path == m.folder).unwrap();
        assert_eq!(matches!(skipped.kind, SkipKind::Unreachable { .. }), unmounted, "unmounted={unmounted}: {:?}", skipped.kind);
        let swept = caller(&m.f, || folders::sweep_refs(m.f.git, folder_log!(m.f), &*m.f.files, ACTOR, &[], &[], &[], FOLDERS_WAIT)).unwrap();
        assert_eq!(swept.deleted, expected_deleted, "unmounted={unmounted}");
        let unreachable = swept.unreachable.iter().map(|folder| folder.path.clone()).collect::<Vec<_>>();
        assert_eq!(unreachable, if unmounted { vec![m.folder.clone()] } else { vec![] }, "unmounted={unmounted}");
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap().is_some(), refs_remain, "unmounted={unmounted}");
        assert_eq!(m.f.git.read_ref(SNAP).unwrap().is_some(), refs_remain, "unmounted={unmounted}");
    }
}

#[test]
fn disk_skips_a_listed_folder_that_answers_gone() {
    let m = Removal::new();
    let zone = m.f.top.join("standing");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    m.f.files.remove_tree(&m.folder).unwrap();
    assert!(m.f.git.worktree_list().unwrap().iter().any(|entry| entry.path == m.folder));
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    assert!(report.folders.iter().any(|folder| folder.path == zone));
    assert!(!report.folders.iter().any(|folder| folder.path == m.folder));
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].path, m.folder);
    let ListedRecord::Folder(record) = &report.skipped[0].record else { panic!("{:?}", report.skipped[0]) };
    assert_eq!(record.kind, FolderKind::Request);
    assert_eq!(record.zone, "red");
    assert_eq!(record.request.as_deref(), Some("one"));
    assert!(matches!(&report.skipped[0].kind, SkipKind::Gone { evidence }
        if Some(evidence.ancestor.as_path()) == m.folder.parent()));
}

#[test]
fn disk_skips_a_listed_folder_that_answers_unreachable() {
    let m = Removal::new();
    let zone = m.f.top.join("standing");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    assert!(m.f.git.worktree_list().unwrap().iter().any(|entry| entry.path == m.folder));
    m.f.files.fail_entry_at(&m.folder, ErrorKind::PermissionDenied);
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    assert!(report.folders.iter().any(|folder| folder.path == zone));
    assert!(!report.folders.iter().any(|folder| folder.path == m.folder));
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].path, m.folder);
    let ListedRecord::Folder(record) = &report.skipped[0].record else { panic!("{:?}", report.skipped[0]) };
    assert_eq!(record.kind, FolderKind::Request);
    assert_eq!(record.zone, "red");
    assert_eq!(record.request.as_deref(), Some("one"));
    assert!(matches!(&report.skipped[0].kind, SkipKind::Unreachable { why }
        if why.to_lowercase().contains("permission denied")));
}

#[test]
fn disk_skips_a_present_folder_it_cannot_read_as_unreadable() {
    let m = Removal::new();
    let zone = m.f.top.join("standing");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    m.f.files.fail_once(Method::MeasureTree, ErrorKind::PermissionDenied.into());
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    assert!(report.folders.iter().any(|folder| folder.path == zone));
    assert!(!report.folders.iter().any(|folder| folder.path == m.folder));
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(report.skipped[0].path, m.folder);
    let ListedRecord::Folder(record) = &report.skipped[0].record else { panic!("{:?}", report.skipped[0]) };
    assert_eq!(record.kind, FolderKind::Request);
    assert_eq!(record.zone, "red");
    assert_eq!(record.request.as_deref(), Some("one"));
    assert!(matches!(&report.skipped[0].kind, SkipKind::Unreadable { why }
        if why.to_lowercase().contains("permission denied")), "{:?}", report.skipped[0].kind);
    m.f.git.fail_once("status_paths", GitError::refusal(vec![], "permission denied"));
    assert!(matches!(folder_unsaved(m.f.git, &*m.f.files, &m.folder, None), Err(FolderError::Git(_))));
}

#[test]
fn disk_returns_io_for_an_unreadable_record_instead_of_skipping_the_folder() {
    let m = Removal::new();
    m.f.files.fail_once(Method::Read, ErrorKind::PermissionDenied.into());
    let result = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]);
    assert!(matches!(result, Err(FolderError::Io { path, .. }) if path == record_path(&m.git_dir)));
}

#[test]
fn disk_returns_git_instead_of_a_partial_report_when_listing_or_estimation_fails() {
    for method in ["worktree_list", "common_dir", "list_refs", "merge_base", "disk_usage_only"] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/zone/red", None, &f.head);
        set_ref(f.git, BRANCH, None, &f.head);
        f.git.fail_once(method, GitError::refusal(vec![], "unavailable"));
        let result = disk(f.git, &*f.files, NOW, 1, &[], &[], &[]);
        assert!(matches!(result, Err(FolderError::Git(_))), "{method}: {result:?}");
    }
}

#[test]
fn disk_returns_the_record_error_of_a_listed_folder_present_or_gone() {
    let m = Removal::new();
    m.f.files.write_whole(&record_path(&m.git_dir), b"not a record").unwrap();
    let present = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]);
    assert!(matches!(&present, Err(FolderError::Record { path, .. }) if *path == record_path(&m.git_dir)), "{present:?}");
    m.f.files.remove_tree(&m.folder).unwrap();
    assert!(m.f.git.worktree_list().unwrap().iter().any(|entry| entry.path == m.folder));
    let gone = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]);
    assert!(matches!(&gone, Err(FolderError::Record { path, .. }) if *path == record_path(&m.git_dir)), "{gone:?}");
}

#[test]
fn disk_folder_unsaved_counts_present_and_skips_gone() {
    let m = Removal::new();
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    let folder = report.folders.iter().find(|folder| folder.path == m.folder).unwrap();
    assert!(folder.volume.is_some());
    assert!(matches!(folder_unsaved(m.f.git, &*m.f.files, &folder.path, folder.volume), Ok(UnsavedOrSkipped::Counts(UnsavedCounts { tracked: 0, untracked: 0 }))));
    m.f.files.remove_tree(&m.folder).unwrap();
    assert!(matches!(folder_unsaved(m.f.git, &*m.f.files, &folder.path, folder.volume), Ok(UnsavedOrSkipped::Skipped(Presence::Gone { .. }))));
}
