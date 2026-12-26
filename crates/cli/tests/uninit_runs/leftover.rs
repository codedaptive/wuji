// codechi:test zit
use std::fs;
use crate::support::raw;
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

#[test]
fn a_stray_file_in_the_locks_folder_is_named_and_uninit_fails() {
    let f = initialized();
    let stray = f.common.join("wuji").join("locks").join("stray.txt");
    fs::create_dir_all(stray.parent().unwrap()).unwrap();
    fs::write(&stray, b"stray").unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 5, "failed");
    assert!(report.strings("lines").contains(&format!("{} is left in Wuji's state", stray.display())));
    assert_eq!(report.text("next"), "repeat the same command");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
    assert!(stray.exists());
    fs::remove_file(stray).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "nothing");
    assert!(!f.common.join("wuji").exists());
}

#[test]
fn a_live_holder_lock_is_busy_and_the_state_is_kept() {
    let f = initialized();
    let lock = f.common.join("wuji").join("locks").join("folder-ghost.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(&lock, format!("pid={}\nhost={}\nkey=ghost\nsince=0\n", std::process::id(), oplog_files::host_name().unwrap())).unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 4, "busy");
    assert!(report.lines().contains(lock.to_str().unwrap()));
    assert!(f.common.join("wuji/config.json").exists());
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
    fs::remove_file(lock).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
}
