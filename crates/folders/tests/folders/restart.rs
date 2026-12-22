// codechi:test zit
use crate::support::{run, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use folders::{make_zone_folder_waiting, restart_zone_waiting, FolderError, RestartZone};
use gitio::{Git, Oid};
use oplog::{read_op_log, KillPidProbe, OpPhase};
use std::path::PathBuf;

fn restart_setup(f: &Fixture) -> (PathBuf, Oid, String) {
    let folder = f.repo.path.join("folder");
    make_zone_folder_waiting(
        &setup(&f.git, &folder), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT,
    ).unwrap();
    let origin = String::from_utf8(run(&f.git, &["branch", "--show-current"])).unwrap();
    for (content, message) in [(b"first\n".as_slice(), "first"), (b"second\n".as_slice(), "second")] {
        write(&f.repo.path, "kit/zone/file", content);
        run(&f.git, &["add", "kit/zone/file"]);
        run(&f.git, &["commit", "-m", message]);
    }
    let start = f.git.rev_parse("HEAD").unwrap().unwrap();
    assert_ne!(f.head, start);
    (folder, start, origin)
}

#[test]
fn restart_keeps_the_old_tip_moves_the_zone_and_reuses_the_operation() {
    let f = Fixture::new();
    let (folder, start, origin) = restart_setup(&f);
    let paths = vec!["kit/dependency".into(), "kit/zone".into()];
    let request = RestartZone {
        zone: "red", start: &start, origin_branch: origin.trim(), paths: &paths,
        actor: "restart-test", key: None, protected: &[], receipts: &|_| false,
    };
    let done_before = read_op_log(&f.common).unwrap().records.iter()
        .filter(|r| r.kind == "folder-restart" && r.phase == OpPhase::Done).count();
    let first = restart_zone_waiting(&f.git, &request, &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(first.kept_ref, format!("refs/wuji/dropped/zone/red/{}", first.op_id));
    assert_eq!(f.git.read_ref(&first.kept_ref).unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), Some(start.clone()));
    assert_eq!(first.old_tip, f.head);
    assert_eq!(first.new_base, start);
    let dir = f.git.git_dir(&folder).unwrap();
    assert_eq!(read_folder_record(&dir).unwrap().unwrap().base, start);
    assert_eq!(run(&Git::new(&folder), &["sparse-checkout", "list"]), b"kit/dependency\nkit/zone\n");
    assert_eq!(std::fs::read(folder.join("kit/zone/file")).unwrap(), b"second\n");
    let second = restart_zone_waiting(&f.git, &request, &KillPidProbe, FOLDERS_WAIT).unwrap();
    assert_eq!(second.kept_ref, first.kept_ref);
    assert_eq!(second.op_id, first.op_id);
    let done_after = read_op_log(&f.common).unwrap().records.iter()
        .filter(|r| r.kind == "folder-restart" && r.phase == OpPhase::Done).count();
    assert_eq!(done_after, done_before + 1);
}

#[test]
fn restart_with_a_reused_key_refuses_after_the_zone_moves_without_changes() {
    let f = Fixture::new();
    let (folder, start, origin) = restart_setup(&f);
    let paths = vec!["kit/dependency".into(), "kit/zone".into()];
    let request = RestartZone {
        zone: "red", start: &start, origin_branch: origin.trim(), paths: &paths,
        actor: "restart-test", key: Some("restart-key"), protected: &[], receipts: &|_| false,
    };
    restart_zone_waiting(&f.git, &request, &KillPidProbe, FOLDERS_WAIT).unwrap();
    write(&folder, "kit/zone/file", b"zone commit\n");
    let zone_git = Git::new(&folder);
    run(&zone_git, &["add", "kit/zone/file"]);
    run(&zone_git, &["commit", "-m", "zone commit"]);
    let dir = f.git.git_dir(&folder).unwrap();
    let snapshot = || (
        f.git.read_ref("refs/heads/zone/red").unwrap(),
        run(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/wuji/dropped/zone/red/"]),
        std::fs::read(folders::record::record_path(&dir)).unwrap(),
        std::fs::read(dir.join("index")).unwrap(),
        std::fs::read(folder.join("kit/zone/file")).unwrap(),
        read_op_log(&f.common).unwrap().records.iter()
            .filter(|r| r.kind == "folder-restart" && r.phase == OpPhase::Done).count(),
    );
    let before = snapshot();
    assert_eq!(before.4, b"zone commit\n");
    let error = restart_zone_waiting(&f.git, &request, &KillPidProbe, FOLDERS_WAIT).unwrap_err();
    match error {
        FolderError::Plan(error) => {
            assert_eq!(error.reason, "operation key restart-key was used before the zone moved on");
        }
        other => panic!("expected a plan refusal, got {other:?}"),
    }
    assert_eq!(snapshot(), before);
}
