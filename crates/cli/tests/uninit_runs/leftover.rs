// codechi:test zit
use std::fs;
use crate::support::raw;
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

#[test]
fn uninit_removes_toml_and_preserves_code_chi_siblings() {
    let f = initialized();
    let code_chi = f.common.join(".code-chi");
    fs::create_dir_all(&code_chi).unwrap();
    fs::write(code_chi.join("wuji.toml"), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    fs::write(code_chi.join("other.toml"), b"other product\n").unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!code_chi.join("wuji.toml").exists());
    assert_eq!(fs::read(code_chi.join("other.toml")).unwrap(), b"other product\n");
    assert!(!f.common.join("wuji").exists());
}

#[test]
fn uninit_preserves_empty_code_chi_directory() {
    let f = initialized();
    let code_chi = f.common.join(".code-chi");
    fs::create_dir_all(&code_chi).unwrap();
    fs::write(code_chi.join("wuji.toml"), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(code_chi.is_dir());
    assert_eq!(fs::read_dir(&code_chi).unwrap().count(), 0);
    assert!(!f.common.join("wuji").exists());
}

#[test]
fn a_stray_file_in_the_locks_folder_is_named_and_uninit_fails() {
    let f = initialized();
    let stray = f.common.join("wuji").join("locks").join("stray.txt");
    fs::create_dir_all(stray.parent().unwrap()).unwrap();
    fs::write(&stray, b"stray").unwrap();
    let toml = f.common.join(".code-chi/wuji.toml");
    fs::create_dir_all(toml.parent().unwrap()).unwrap();
    fs::write(&toml, b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    let sibling = toml.parent().unwrap().join("other.toml");
    fs::write(&sibling, b"other product\n").unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 5, "failed");
    assert!(report.strings("lines").contains(&format!("{} is left in Wuji's state", stray.display())));
    assert_eq!(report.text("next"), "repeat the same command");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
    assert!(stray.exists());
    assert!(!f.common.join("wuji/config.json").exists());
    assert_eq!(fs::read(&toml).unwrap(), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n");
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 5, "failed");
    assert!(report.strings("lines").contains(&format!("{} is left in Wuji's state", stray.display())));
    assert_eq!(fs::read(&toml).unwrap(), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n");
    assert!(stray.exists());
    fs::remove_file(stray).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "nothing");
    assert!(!f.common.join("wuji").exists());
    assert!(!toml.exists());
    assert_eq!(fs::read(sibling).unwrap(), b"other product\n");
    assert!(toml.parent().unwrap().is_dir());
}

#[test]
fn a_live_holder_lock_is_busy_and_the_state_is_kept() {
    let f = initialized();
    let lock = f.common.join("wuji").join("locks").join("folder-ghost.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(&lock, format!("pid={}\nhost={}\nkey=ghost\nsince=0\n", std::process::id(), oplog_files::host_name().unwrap())).unwrap();
    let toml = f.common.join(".code-chi/wuji.toml");
    fs::create_dir_all(toml.parent().unwrap()).unwrap();
    fs::write(&toml, b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 4, "busy");
    assert!(report.lines().contains(lock.to_str().unwrap()));
    assert_eq!(fs::read(&toml).unwrap(), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n");
    assert!(f.common.join("wuji/config.json").exists());
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/req/", "refs/heads/zone/", "refs/heads/try/", "refs/wuji/"]), b"");
    fs::remove_file(lock).unwrap();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
}
