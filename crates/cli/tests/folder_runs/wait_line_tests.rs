// codechi:test zit
use std::{fs, process::{Command, Stdio}};

use crate::{json, support::{with_store, CHILD_ENV}};
use super::set_aside_support::Fixture;
use wuji_api::GitFolder;

#[test]
fn remove_drop_reports_folder_lock_wait() {
    let mut failed = Vec::new();
    for (name, json_output, bound) in [
        ("plain wait", false, "1"),
        ("json wait", true, "1"),
        ("plain no wait", false, "0"),
        ("json no wait", true, "0"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new(false);
            fs::write(f.request.join("src/file"), b"unsaved work\n").unwrap();
            let admin_dir = f.git.worktree_list().unwrap().into_iter()
                .find(|entry| entry.branch.as_deref() == Some("refs/heads/req/core/task"))
                .and_then(|entry| entry.admin_dir).unwrap();
            let id = admin_dir.file_name().and_then(|name| name.to_str()).unwrap();
            let holder = wuji_types::LockRecord {
                pid: std::process::id(), host: oplog_files::host_name().unwrap(),
                key: "remove-drop-folder-id-holder".into(), start: None, since: 456,
            };
            let held = with_store(&f.common, |store| {
                oplog::acquire_lock_in(store, &wuji_types::LockName::Folder(id.to_owned()), &holder)
            }).unwrap();
            let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
            command.current_dir(&f.repo.path).env_clear().envs(CHILD_ENV)
                .env("PATH", std::env::var_os("PATH").unwrap())
                .env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path)
                .env("TMPDIR", &f.tmp.0).env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
                .env("CODETEAM_SESSION", "set-aside-test").env("WUJI_FOLDERS_WAIT_SECS", bound)
                .stdin(Stdio::null());
            if json_output { command.arg("--json"); }
            command.args(["--actor", "harness", "folder", "remove", f.request.to_str().unwrap(), "--drop"]);
            let output = command.output().unwrap();
            oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap();
            let stderr = output.stderr.clone();
            let expected = if bound == "0" { String::new() } else {
                format!("waiting for folder-{id} held by pid {} on {} for op {} since {} (unix seconds)\n",
                    holder.pid, holder.host, holder.key, holder.since)
            };
            assert_eq!(stderr, expected.as_bytes(), "{name}");
            if json_output && bound == "0" {
                json::check(output, "folder", 4, "busy");
            } else if json_output {
                let report = json::read_allowing_stderr(output, "folder", 4);
                assert_eq!(report.text("outcome"), "busy", "{name}");
            } else {
                assert_eq!(output.status.code(), Some(4), "{name}: {output:?}");
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "PASS" } else { "FAIL" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
