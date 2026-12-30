// codechi:test zit
use std::{fs, path::Path, process::{Command, Stdio}};
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

#[test]
fn no_config_clears_dead_locks_only_when_nothing_is_left() {
    for (name, left, exit, outcome) in [
        ("nothing left", false, 0, "nothing"),
        ("something left", true, 3, "no-config"),
    ] {
        let f = initialized();
        if left {
            fs::remove_file(f.common.join("wuji/config.json")).unwrap();
        } else {
            run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
        }
        let code_chi = f.common.join(".code-chi");
        fs::create_dir_all(&code_chi).unwrap();
        let toml = code_chi.join("wuji.toml");
        fs::write(&toml, b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
        fs::write(code_chi.join("other.toml"), b"other product\n").unwrap();
        let mut process = Command::new(env!("CARGO_BIN_EXE_ccwuji")).arg("--version").stdout(Stdio::null()).spawn().unwrap();
        let pid = process.id();
        process.wait().unwrap();
        let state = f.common.join("wuji");
        let lock = state.join("locks/folder-ghost.lock");
        fs::create_dir_all(lock.parent().unwrap()).unwrap();
        fs::write(&lock, format!("pid={pid}\nhost={}\nkey=ghost\nsince=0\n", oplog_files::host_name().unwrap())).unwrap();
        run(&f, f.git.repo(), &["uninit"], "uninit", exit, outcome);
        assert_eq!(lock.exists(), left, "{name}: lock presence");
        assert_eq!(state.exists(), left, "{name}: state presence");
        assert_eq!(toml.exists(), left, "{name}: TOML presence");
        assert_eq!(fs::read(code_chi.join("other.toml")).unwrap(), b"other product\n", "{name}: sibling");
    }
}

#[test]
fn no_config_removes_state_before_toml_unlink_failure() {
    let f = initialized();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    let toml = f.common.join(".code-chi/wuji.toml");
    fs::create_dir_all(&toml).unwrap();
    let state = f.common.join("wuji");
    fs::create_dir_all(&state).unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 5, "failed");
    assert_eq!(
        report.strings("lines").iter().find_map(|line| {
            line.strip_suffix(" is left in Wuji's state").map(Path::new)
        }),
        Some(toml.as_path()),
        "{}", report.lines(),
    );
    assert!(toml.is_dir());
    assert!(!state.exists());
}

#[test]
fn no_config_live_lock_keeps_toml() {
    let f = initialized();
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    let toml = f.common.join(".code-chi/wuji.toml");
    fs::create_dir_all(toml.parent().unwrap()).unwrap();
    fs::write(&toml, b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n").unwrap();
    let lock = f.common.join("wuji/locks/folder-ghost.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    fs::write(&lock, format!("pid={}\nhost={}\nkey=ghost\nsince=0\n", std::process::id(), oplog_files::host_name().unwrap())).unwrap();
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 4, "busy");
    assert_eq!(
        report.strings("lines").iter().find_map(|line| {
            let (path, _) = line.strip_prefix("the lock ")?.rsplit_once(" is held by pid ")?;
            Some(Path::new(path))
        }),
        Some(lock.as_path()),
        "{}", report.lines(),
    );
    assert_eq!(fs::read(&toml).unwrap(), b"[merge]\nunion_tables = { \"jin.toml\" = \"check\" }\n");
    assert!(lock.exists());
}
