// codechi:test rit
use std::{fs, path::{Path, PathBuf}};
use crate::support::raw;
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

fn siblings(folder: &Path) -> Vec<PathBuf> {
    let prefix = format!(".{}.wuji-set-aside.", folder.file_name().unwrap().to_string_lossy());
    fs::read_dir(folder.parent().unwrap()).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().starts_with(&prefix)).collect()
}

#[test]
fn removed_folder_directories_are_finished_on_repeat() {
    let f = initialized();
    fs::remove_dir_all(&f.request).unwrap();
    fs::remove_dir_all(&f.zone).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
    let worktrees = String::from_utf8(raw(&f.git, &["worktree", "list", "--porcelain"])).unwrap();
    assert!(!worktrees.contains(f.request.to_str().unwrap()));
    assert!(!worktrees.contains(f.zone.to_str().unwrap()));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
}

#[test]
fn git_refusal_sweeps_earlier_set_aside_then_repeat_finishes() {
    let f = initialized();
    let tries = f.root.join("tries");
    run(&f, &f.request, &["folder", "attempts", "1", tries.to_str().unwrap()], "folder", 0, "made");
    let attempt = tries.join("try-1");
    let modules = f.git.git_dir(&f.request).unwrap().join("modules");
    fs::create_dir(&modules).unwrap();
    let branches = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"]);
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 5, "failed");
    assert!(report.lines().contains(f.request.to_str().unwrap()));
    assert!(!attempt.exists());
    assert!(f.request.exists());
    assert!(f.zone.exists());
    assert!(siblings(&attempt).is_empty());
    let set_aside = f.common.join("wuji/set-aside");
    assert!(!set_aside.exists() || fs::read_dir(set_aside).unwrap().next().is_none());
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"]), branches);
    assert!(f.common.join("wuji/config.json").exists());
    fs::remove_dir(modules).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
    assert!(!f.request.exists());
    assert!(!f.zone.exists());
}

#[test]
fn repeat_removes_empty_lock_and_state_directories() {
    let f = initialized();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    let state = f.common.join("wuji");
    fs::create_dir_all(state.join("locks")).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "nothing");
    assert!(!state.exists());
}
