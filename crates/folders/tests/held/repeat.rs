// codechi:test rit
use crate::support::folder_log;
use wuji_system::System;
use crate::support::{run, run_output, setup, write, Fixture};
use folders::make_request_folder_waiting;
use crate::FOLDERS_WAIT;
use folders::make::read_folder_record;
use gitio::Git;
use oplog::oplog_path;
use std::fs;

#[test]
fn same_record_repeat_during_conflicted_rebase_preserves_unmerged_index_and_work() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    let s = setup(&f.git, &path);
    let record = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let local = Git::new(&path);
    write(&path, "kit/zone/conflict", b"request side\n");
    run(&local, &["add", "kit/zone/conflict"]);
    run(&local, &["commit", "-m", "request change"]);
    write(&f.repo.path, "kit/zone/conflict", b"onto side\n");
    run(&f.git, &["add", "kit/zone/conflict"]);
    run(&f.git, &["commit", "-m", "onto change"]);
    let onto = f.git.rev_parse("HEAD").unwrap().unwrap();
    let out = run_output(&local, &["rebase", "--onto", onto.as_str(), f.head.as_str()]);
    assert_eq!(out.status.code(), Some(1));
    let unmerged = run(&local, &["ls-files", "--unmerged", "-z"]);
    assert!(!unmerged.is_empty());
    let git_dir = f.git.git_dir(&path).unwrap();
    assert!(git_dir.join("rebase-merge").exists());
    let index_before = fs::read(git_dir.join("index")).unwrap();
    let conflict_before = fs::read(path.join("kit/zone/conflict")).unwrap();
    let log_before = fs::read(oplog_path(&f.common)).unwrap();
    let result = make_request_folder_waiting(&s, folder_log!(f), "red", "one", &["kit/zone".into()], FOLDERS_WAIT);
    assert_eq!(run(&local, &["ls-files", "--unmerged", "-z"]), unmerged);
    assert_eq!(fs::read(git_dir.join("index")).unwrap(), index_before);
    assert_eq!(fs::read(path.join("kit/zone/conflict")).unwrap(), conflict_before);
    assert!(git_dir.join("rebase-merge").exists());
    assert_eq!(read_folder_record(&System, &git_dir).unwrap(), Some(record.clone()));
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), log_before);
    assert!(!f.common.join("wuji/locks/folders.lock").exists());
    assert_eq!(result.unwrap(), record, "same record is returned without refusal");
}
