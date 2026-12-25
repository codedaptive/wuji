// codechi:test zit
use super::maintenance_support::{edit_volume, records, refs, Removal, BRANCH, SNAP};
use crate::support::{folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::{
    disk, folder_unsaved, make_checkout_folder_waiting, make_request_folder_waiting, make_zone_folder_waiting, sweep_build,
};
use wuji_types::{
    CheckoutRecord, FolderError, FolderKind, FsEntryKind, ListedRecord, ProtectedRef, UnsavedCounts, UnsavedOrSkipped,
};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use system_memory::{Memory, Method};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};

const NOW: u64 = 1_500_000_000;

fn stamp_tree(f: &Fixture, root: &Path, seconds: u64) {
    for path in f.files.tree().into_keys() {
        let Ok(rest) = path.strip_prefix(root) else { continue };
        if rest.as_os_str().is_empty() || rest.iter().any(|part| part == ".git") { continue; }
        f.files.set_mtime(&path, seconds);
    }
}

fn contents(f: &Fixture, path: &Path) -> Option<Vec<u8>> {
    f.files.read(path).unwrap()
}

#[test]
fn disk_lists_only_live_wuji_folders_measures_literal_bytes_and_mtimes_and_counts_shared_store_once() {
    let m = Removal::new();
    let objects = m.f.common.join("objects");
    write(&m.f, &objects, "ab/seed", &[b's'; 20]);
    let before_store = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap().store_bytes;
    assert_eq!(before_store, 20);
    let zone = m.f.top.join("standing");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    let vanished = m.f.top.join("vanished");
    make_request_folder_waiting(&setup(&m.f, &vanished), folder_log!(m.f), "red", "ghost", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    m.f.files.remove_tree(&vanished).unwrap();
    assert!(m.f.git.worktree_list().unwrap().iter().any(|w| w.path == vanished));
    write(&m.f, &zone, "local", b"abc");
    write(&m.f, &zone, "nested/target/file", b"12345");
    write(&m.f, &zone, "nested/.git/meta", b"meta");
    write(&m.f, &zone, "target/build", b"build!!");
    write(&m.f, &zone, ".git", b"gitdir: elsewhere\n");
    write(&m.f, &m.folder, ".git", b"gitdir: elsewhere\n");
    write(&m.f, &m.f.top, "external-large", &[b'x'; 1024]);
    m.f.files.make_link(Path::new("../external-large"), &zone.join("link"));
    stamp_tree(&m.f, &zone, 1_000_000_000);
    stamp_tree(&m.f, &m.folder, 1_000_000_000);
    m.f.files.set_mtime(&zone.join("local"), 2_000_000_000);
    m.f.files.set_mtime(&zone.join("target/build"), 2_100_000_000);
    for name in ["refs/wuji/snap/red/closed", SNAP, "refs/tags/v1"] { set_ref(m.f.git, name, None, &m.f.head); }
    write(&m.f, &objects, "integration-accounting", b"thirteen-byte");
    let before_log = records(&m.f);
    let before_refs = refs(m.f.git);
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    let mut names = report.folders.iter().map(|folder| folder.path.clone()).collect::<Vec<_>>();
    names.sort();
    let mut expected = vec![m.folder.clone(), zone.clone()];
    expected.sort();
    assert_eq!(names, expected, "neither the main checkout nor the vanished worktree is a Wuji folder");
    let z = report.folders.iter().find(|folder| folder.path == zone).unwrap();
    assert_eq!(z.files_bytes, 50 + 17);
    assert_eq!(z.build_bytes, 7);
    assert_eq!(z.newest, Some(2_100_000_000));
    let ListedRecord::Folder(record) = &z.record else { panic!("{:?}", z.record) };
    assert_eq!(record.kind, FolderKind::Zone);
    assert_eq!(record.zone, "red");
    assert_eq!(record.request, None);
    assert_eq!(record.base, m.f.head);
    let req = report.folders.iter().find(|folder| folder.path == m.folder).unwrap();
    assert_eq!(req.files_bytes, 38);
    assert_eq!(req.build_bytes, 0);
    assert_eq!(req.newest, Some(1_000_000_000));
    let ListedRecord::Folder(record) = &req.record else { panic!("{:?}", req.record) };
    assert_eq!(record.kind, FolderKind::Request);
    assert_eq!(record.zone, "red");
    assert_eq!(record.request.as_deref(), Some("one"));
    assert_eq!(record.base, m.f.head);
    assert_eq!(report.store_bytes, before_store + 13, "adding linked folders must not multiply shared object bytes");
    assert_eq!(report.refs, vec![("refs/heads".into(), 1), ("refs/heads/req".into(), 2), ("refs/heads/zone".into(), 1), ("refs/tags".into(), 1), ("refs/wuji/snap".into(), 2)]);
    assert_eq!(report.sweep.bytes, 0, "old request has no target; future-touched zone is not idle");
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(records(&m.f), before_log);
    let link = m.f.files.entry(&zone.join("link")).unwrap().unwrap();
    assert_eq!((link.kind, link.target), (FsEntryKind::Link, Some(PathBuf::from("../external-large"))));
}

#[test]
fn disk_lists_a_checkout_with_its_checkout_record() {
    for gone in [false, true] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/topic", None, &f.head);
        let path = f.top.join("checkout");
        make_checkout_folder_waiting(
            &setup(&f, &path), folder_log!(f), "refs/heads/topic", "refs/heads/fix-a", &["kit/zone".into()], &f.head,
            FOLDERS_WAIT,
        ).unwrap();
        if gone { f.files.remove_tree(&path).unwrap(); }
        let report = disk(f.git, &*f.files, NOW, 1, &[], &[], &[]).unwrap();
        let folders = report.folders.into_iter().map(|folder| (folder.path, folder.record)).collect::<Vec<_>>();
        let skipped = report.skipped.into_iter().map(|folder| (folder.path, folder.record)).collect::<Vec<_>>();
        let listed = vec![(path, ListedRecord::Checkout(CheckoutRecord {
            branch: "refs/heads/fix-a".into(),
            parent: "refs/heads/topic".into(),
            base: f.head.clone(),
            paths: vec!["kit/zone".into()],
            actor: "folder-integration-caller".into(),
        }))];
        let expected = if gone { (vec![], listed) } else { (listed, vec![]) };
        assert_eq!((folders, skipped), expected, "gone={gone}");
    }
}

#[test]
fn disk_counts_a_target_file_and_the_time_but_not_bytes_of_a_child_directory() {
    let m = Removal::new();
    write(&m.f, &m.folder, "target", b"build");
    let child = m.folder.join("empty");
    m.f.files.create_dir_all(&child).unwrap();
    m.f.files.set_mtime(&child, NOW);
    assert!(m.f.files.entry(&m.f.common.join("objects")).unwrap().is_none());
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    let folder = &report.folders[0];
    assert_eq!((folder.files_bytes, folder.build_bytes, folder.newest), (38, 5, Some(NOW)));
    assert_eq!(report.store_bytes, 0);
}

#[test]
fn disk_lists_retained_drops_and_estimates_only_the_joined_request_snapshot_and_extra() {
    let f = Fixture::new();
    let extra = "refs/checkpoints/one";
    for name in [BRANCH, "refs/heads/zone/red"] {
        set_ref(f.git, name, None, &f.head);
    }
    set_ref(f.git, SNAP, None, &f.git.write_blob(b"snap").unwrap());
    set_ref(f.git, extra, None, &f.git.write_blob(b"extra").unwrap());
    set_ref(f.git, "refs/wuji/dropped/red/one/id/branch", None, &f.git.write_blob(b"retained").unwrap());
    let report = disk(f.git, &*f.files, NOW, 1, &[], &[extra.into()], &[]).unwrap();
    assert!(report.refs.contains(&("refs/wuji/dropped".into(), 1)));
    assert_eq!(report.sweep.bytes, 9);
    assert!(report.sweep.reason.unwrap().contains("3 refs"));
}

#[test]
fn disk_refuses_forbidden_and_protected_extras_instead_of_estimating() {
    let f = Fixture::new();
    let protected = [ProtectedRef { refname: "refs/checkpoints/kept".into(), by: "owner".into() }];
    for name in ["refs/heads/main", "refs/checkpoints/kept"] {
        let result = disk(f.git, &*f.files, NOW, 1, &[], &[name.into()], &protected);
        assert!(matches!(result, Err(FolderError::ExtraRefRefused { refname, .. }) if refname == name), "{name}");
    }
}

#[test]
fn disk_sweep_figure_matches_exact_idle_build_deletion_while_recent_folder_main_and_other_files_survive() {
    let m = Removal::new();
    let zone = m.f.top.join("idle-zone");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    write(&m.f, &zone, "target/build", b"1234567");
    write(&m.f, &zone, "nested/target/keep", b"ok");
    write(&m.f, &m.folder, "target/build", b"12345");
    write(&m.f, &m.f.top, "target/main-build", b"main stays\n");
    stamp_tree(&m.f, &zone, 1_000_000_000);
    stamp_tree(&m.f, &m.folder, 1_000_000_000);
    m.f.files.set_mtime(&m.folder.join("target/build"), 2_000_000_000);
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    assert_eq!(report.sweep.bytes, 7);
    let result = sweep_build(m.f.git, &*m.f.files, NOW, 1).unwrap();
    assert_eq!(result.removed, vec![zone.join("target")]);
    assert_eq!(result.freed_bytes, 7);
    assert_eq!(result.freed_bytes, report.sweep.bytes);
    assert!(m.f.files.entry(&zone.join("target")).unwrap().is_none());
    assert_eq!(contents(&m.f, &zone.join("nested/target/keep")), Some(b"ok".to_vec()));
    assert_eq!(contents(&m.f, &zone.join("kit/zone/file")), Some(b"zone\n".to_vec()));
    assert_eq!(contents(&m.f, &m.folder.join("target/build")), Some(b"12345".to_vec()));
    assert_eq!(contents(&m.f, &m.f.top.join("target/main-build")), Some(b"main stays\n".to_vec()));
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(records(&m.f), before_log);
    let repeat = sweep_build(m.f.git, &*m.f.files, NOW, 1).unwrap();
    assert!(repeat.removed.is_empty());
    assert_eq!(repeat.freed_bytes, 0);
}

#[test]
fn sweep_build_removes_live_idle_build_and_leaves_records_refs_and_worktrees() {
    let m = Removal::new();
    let unreachable = m.f.top.join("unreachable");
    make_request_folder_waiting(&setup(&m.f, &unreachable), folder_log!(m.f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let volume = m.f.files.volume_of(&unreachable).unwrap();
    let record = folders::record::record_path(&m.f.git.git_dir(&unreachable).unwrap());
    edit_volume(&m.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    let idle = m.f.top.join("idle-zone");
    make_zone_folder_waiting(&setup(&m.f, &idle), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    write(&m.f, &idle, "target/build", b"1234567");
    stamp_tree(&m.f, &idle, 1_000_000_000);
    m.f.files.remove_tree(&m.folder).unwrap();
    m.f.files.remove_tree(&unreachable).unwrap();
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    let before_record = m.f.files.read(&record).unwrap();
    let before_worktrees = m.f.git.worktree_list().unwrap();
    let result = sweep_build(m.f.git, &*m.f.files, NOW, 1).unwrap();
    assert_eq!(result.removed, vec![idle.join("target")]);
    assert_eq!(result.freed_bytes, 7);
    assert!(result.unreadable.is_empty());
    assert!(m.f.files.entry(&idle.join("target")).unwrap().is_none());
    assert_eq!(m.f.files.read(&record).unwrap(), before_record);
    assert_eq!(m.f.git.worktree_list().unwrap(), before_worktrees);
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(records(&m.f), before_log);
}

#[test]
fn sweep_build_skips_gone_and_unreachable_folders_git_lists_as_live_without_measuring_them() {
    let m = Removal::new();
    let unreachable = m.f.top.join("unreachable");
    make_request_folder_waiting(&setup(&m.f, &unreachable), folder_log!(m.f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let volume = m.f.files.volume_of(&unreachable).unwrap();
    let record = folders::record::record_path(&m.f.git.git_dir(&unreachable).unwrap());
    edit_volume(&m.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    m.f.files.remove_tree(&m.folder).unwrap();
    m.f.files.remove_tree(&unreachable).unwrap();
    let git_files = Arc::new(Memory::new());
    git_files.create_dir_all(&m.folder).unwrap();
    git_files.create_dir_all(&unreachable).unwrap();
    let git = (*m.f.git).clone().with_files(git_files);
    let worktrees = git.worktree_list().unwrap();
    assert!(worktrees.iter().any(|w| w.path == m.folder && !w.prunable));
    assert!(worktrees.iter().any(|w| w.path == unreachable && !w.prunable));
    m.f.files.fail_once(Method::MeasureTree, ErrorKind::PermissionDenied.into());
    let result = sweep_build(&git, &*m.f.files, NOW, 1).unwrap();
    assert!(result.unreadable.is_empty());
    assert_eq!(m.f.files.measure_tree(&m.f.top, &[]).unwrap_err().kind(), ErrorKind::PermissionDenied);
}

#[test]
fn sweep_build_skips_a_present_folder_it_cannot_read_and_sweeps_the_rest() {
    let m = Removal::new();
    let zone = m.f.top.join("standing");
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    write(&m.f, &m.folder, "target/build", b"12345");
    write(&m.f, &zone, "target/build", b"1234567");
    stamp_tree(&m.f, &m.folder, 1_000_000_000);
    stamp_tree(&m.f, &zone, 1_000_000_000);
    m.f.files.fail_once(Method::MeasureTree, ErrorKind::PermissionDenied.into());
    let result = sweep_build(m.f.git, &*m.f.files, NOW, 1).unwrap();
    assert_eq!(result.removed, vec![zone.join("target")]);
    assert_eq!(result.freed_bytes, 7);
    assert_eq!(result.unreadable, vec![(m.folder.clone(), "permission denied".to_string())]);
    assert_eq!(contents(&m.f, &m.folder.join("target/build")), Some(b"12345".to_vec()));
    assert!(m.f.files.entry(&zone.join("target")).unwrap().is_none());
}

#[test]
fn sweep_never_follows_or_deletes_a_symlink_build_dir_even_when_selected_as_idle() {
    let m = Removal::new();
    write(&m.f, &m.f.top, "outside-target/keep", b"external build stays\n");
    m.f.files.make_link(Path::new("../outside-target"), &m.folder.join("target"));
    let result = sweep_build(m.f.git, &*m.f.files, NOW, 0).unwrap();
    assert!(result.removed.is_empty());
    assert_eq!(result.freed_bytes, 0);
    assert_eq!(m.f.files.entry(&m.folder.join("target")).unwrap().unwrap().kind, FsEntryKind::Link);
    assert_eq!(contents(&m.f, &m.f.top.join("outside-target/keep")), Some(b"external build stays\n".to_vec()));
    let report = disk(m.f.git, &*m.f.files, NOW, 0, &[], &[], &[]).unwrap();
    assert_eq!(report.folders[0].build_bytes, 17, "symlink length, not the target's bytes");
}

#[test]
fn empty_recorded_worktree_has_zero_files_and_missing_build_has_zero_bytes_and_no_newest_time() {
    let m = Removal::new();
    m.f.files.remove_tree(&m.folder).unwrap();
    write(&m.f, &m.folder, ".git", b"gitdir: elsewhere\n");
    let report = disk(m.f.git, &*m.f.files, NOW, 1, &[], &[], &[]).unwrap();
    assert_eq!(report.folders.len(), 1);
    assert_eq!(report.folders[0].path, m.folder);
    assert_eq!(report.folders[0].files_bytes, 0);
    assert_eq!(report.folders[0].build_bytes, 0);
    assert_eq!(report.folders[0].newest, None);
}

#[test]
fn unsaved_clean_folder_counts_zero() {
    let m = Removal::new();
    assert!(matches!(
        folder_unsaved(m.f.git, &*m.f.files, &m.folder, None),
        Ok(UnsavedOrSkipped::Counts(UnsavedCounts { tracked: 0, untracked: 0 }))
    ));
}

#[test]
fn unsaved_status_leaves_index_bytes_unchanged() {
    let m = Removal::new();
    m.f.files.set_mtime(&m.folder.join("kit/zone/file"), 2_000_000_000);
    let before = m.f.git.index_tree(&m.folder).unwrap();
    let counts = folder_unsaved(m.f.git, &*m.f.files, &m.folder, None);
    let after = m.f.git.index_tree(&m.folder).unwrap();
    assert!(matches!(counts, Ok(UnsavedOrSkipped::Counts(UnsavedCounts { tracked: 0, untracked: 0 }))));
    assert_eq!(before, after, "a status run that rewrote the index would change its tree");
}

#[test]
fn unsaved_counts_changed_and_untracked_files_without_writing() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"edited content\n");
    write(&m.f, &m.folder, "new-file", b"one\n");
    write(&m.f, &m.folder, "nested/new-file", b"two\n");
    let before_log = records(&m.f);
    let before_refs = refs(m.f.git);
    assert!(matches!(
        folder_unsaved(m.f.git, &*m.f.files, &m.folder, None),
        Ok(UnsavedOrSkipped::Counts(UnsavedCounts { tracked: 1, untracked: 2 }))
    ));
    assert_eq!(records(&m.f), before_log);
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(contents(&m.f, &m.folder.join("kit/zone/file")), Some(b"edited content\n".to_vec()));
}
