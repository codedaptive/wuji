// codechi:test zit
use super::maintenance_support::records;
use crate::support::{commit, folder_log, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::record::record_path;
use folders::{make_zone_folder_waiting, restart_zone_waiting, FolderError, RestartZone};
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};
use wuji_types::{Oid, OpPhase};

const ORIGIN_BRANCH: &str = "main";

fn zone_paths() -> Vec<String> {
    vec!["kit/dependency".into(), "kit/zone".into()]
}

fn restart_of<'a>(start: &'a Oid, paths: &'a [String], key: Option<&'a str>) -> RestartZone<'a> {
    RestartZone {
        zone: "red", start, origin_branch: ORIGIN_BRANCH, paths,
        actor: "restart-test", key, protected: &[], receipts: &|_| false,
    }
}

fn done_restarts(f: &Fixture) -> usize {
    records(f).iter().filter(|r| r.kind == "folder-restart" && r.phase == OpPhase::Done).count()
}

fn restart_setup(f: &Fixture) -> (PathBuf, Oid) {
    let folder = f.top.join("folder");
    make_zone_folder_waiting(
        &setup(f, &folder), folder_log!(f), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT,
    ).unwrap();
    write(f, &f.top, "kit/zone/file", b"first\n");
    commit(f, &f.top, "first");
    write(f, &f.top, "kit/zone/file", b"second\n");
    let start = commit(f, &f.top, "second");
    assert_ne!(f.head, start);
    (folder, start)
}

#[test]
fn restart_keeps_the_old_tip_moves_the_zone_and_reuses_the_operation() {
    let f = Fixture::new();
    let (folder, start) = restart_setup(&f);
    let paths = zone_paths();
    let request = restart_of(&start, &paths, None);
    let done_before = done_restarts(&f);
    let first = restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT).unwrap();
    assert_eq!(first.kept_ref, format!("refs/wuji/dropped/zone/red/{}", first.op_id));
    assert_eq!(f.git.read_ref(&first.kept_ref).unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), Some(start.clone()));
    assert_eq!(first.old_tip, f.head);
    assert_eq!(first.new_base, start);
    let dir = f.git.git_dir(&folder).unwrap();
    assert_eq!(read_folder_record(&*f.files, &dir).unwrap().unwrap().base, start);
    assert_eq!(f.git.sparse_list(&folder).unwrap(), [PathBuf::from("kit/dependency"), PathBuf::from("kit/zone")]);
    assert_eq!(f.files.read(&folder.join("kit/zone/file")).unwrap(), Some(b"second\n".to_vec()));
    let second = restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT).unwrap();
    assert_eq!(second.kept_ref, first.kept_ref);
    assert_eq!(second.op_id, first.op_id);
    assert_eq!(done_restarts(&f), done_before + 1);
}

#[test]
fn restart_refuses_a_zone_whose_folder_is_gone() {
    let f = Fixture::new();
    let (folder, start) = restart_setup(&f);
    f.files.remove_tree(&folder).unwrap();
    let paths = zone_paths();
    let request = restart_of(&start, &paths, None);
    let result = restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT);
    let expected = format!("{} is gone", folder.display());
    assert!(matches!(&result, Err(FolderError::Plan(e)) if e.reason == expected), "{result:?}");
}

#[test]
fn restart_with_a_reused_key_refuses_after_the_zone_moves_without_changes() {
    let f = Fixture::new();
    let (folder, start) = restart_setup(&f);
    let paths = zone_paths();
    let request = restart_of(&start, &paths, Some("restart-key"));
    restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT).unwrap();
    write(&f, &folder, "kit/zone/file", b"zone commit\n");
    commit(&f, &folder, "zone commit");
    let dir = f.git.git_dir(&folder).unwrap();
    let snapshot = || (
        f.git.read_ref("refs/heads/zone/red").unwrap(),
        f.git.list_refs("refs/wuji/dropped/zone/red/").unwrap(),
        f.files.read(&record_path(&dir)).unwrap(),
        f.git.index_tree(&folder).unwrap(),
        f.files.read(&folder.join("kit/zone/file")).unwrap(),
        done_restarts(&f),
    );
    let before = snapshot();
    assert_eq!(before.4, Some(b"zone commit\n".to_vec()));
    let error = restart_zone_waiting(f.git, folder_log!(f), &*f.files, &request, FOLDERS_WAIT).unwrap_err();
    match error {
        FolderError::Plan(error) => {
            assert_eq!(error.reason, "operation key restart-key was used before the zone moved on");
        }
        other => panic!("expected a plan refusal, got {other:?}"),
    }
    assert_eq!(snapshot(), before);
}
