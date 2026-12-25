// codechi:test zit
use std::{fs, process::{Command, Stdio}};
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
    }
}
