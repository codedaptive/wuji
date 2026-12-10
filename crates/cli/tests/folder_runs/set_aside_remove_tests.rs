use std::fs;
use super::set_aside_support::{stdout, Fixture};
use crate::json;

#[test]
fn set_aside_remove_clean() {
    let f = Fixture::new(false);
    let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap()]);
    let text = stdout(&out);
    let report = json::check(out, "folder", 0, "removed");
    f.assert_clean(&f.request);
    assert!(text.contains("\"set_aside_left\":null"), "{text}");
    assert!(report.is_null("set_aside_left"));
}

// A git shim script: testkit's #!/bin/sh shim removes the lock before running real git.
#[cfg(unix)]
#[test]
fn set_aside_remove_failed_lock_release_and_sweep() {
    use std::{path::Path, process::{Command, Stdio}};
    use crate::support::{pass_testkit_real_git, CHILD_ENV};
    use testkit::{path_with_first, write_git_path_shim};

    let f = Fixture::new(false);
    let lock = oplog::lock_path(&f.common, &oplog::LockName::Join("core".into())).unwrap();
    let bin = f.tmp.0.join("git-shim");
    fs::create_dir(&bin).unwrap();
    write_git_path_shim(&bin, b"rm -f \"$WUJI_TEST_LOCK\"\nexec \"$real_git\" \"$@\"\n").unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    command.current_dir(&f.repo.path).env_clear().envs(CHILD_ENV)
        .env("PATH", path_with_first(&bin)).env("WUJI_TEST_LOCK", &lock)
        .env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path)
        .env("TMPDIR", &f.tmp.0).env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "set-aside-test").stdin(Stdio::null())
        .args(["--json", "--actor", "harness", "folder", "remove", f.request.to_str().unwrap()]);
    pass_testkit_real_git(&mut command);
    let report = json::check(command.output().unwrap(), "folder", 5, "failed");
    let object = report.object("set_aside_left");
    let path = match &object.iter().find(|(key, _)| key == "path").unwrap().1 {
        json::Value::Text(path) => path, other => panic!("path: {other:?}"),
    };
    let why = "the lock was not released, so nothing was deleted";
    assert_eq!(object.len(), 2);
    assert!(object.contains(&("why".into(), json::Value::Text(why.into()))));
    assert_eq!(report.strings("lines"), &[
        format!("{} is not ours to release: no lock file, so nothing to release", lock.display()),
        format!("its files set aside at {path} were not all deleted: {why}"),
    ]);
    assert_eq!(report.text("next"), "repeat the same command, then ccwuji sweep");
    assert!(!f.request.exists());
    assert_eq!(fs::read(Path::new(path).join("src/file")).unwrap(), b"base\n");
    assert_eq!(f.git.worktree_list().unwrap().len(), 1);
    assert_eq!(f.git.read_ref("refs/heads/req/core/task").unwrap(), None);
    assert_eq!(f.git.read_ref(&folders::plan::snap_ref("core", "task").unwrap()).unwrap(), None);

    let sweep = json::read(f.run(&f.repo.path, &["sweep"]), "sweep", 0);
    assert_eq!(sweep.strings("set_aside"), std::slice::from_ref(path));
    assert!(sweep.lines().lines().any(|line| line == format!("deleted files set aside at {path}")));
    assert!(!Path::new(path).exists());
    f.assert_clean(&f.request);
}

#[cfg(unix)]
#[test]
fn set_aside_remove_failed_deletion_and_sweep() {
    use std::{os::unix::fs::PermissionsExt, path::{Path, PathBuf}};
    struct Restore { parent: PathBuf, name: String }
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Ok(entries) = fs::read_dir(&self.parent) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name == self.name || name.starts_with(&format!(".{}.wuji-set-aside.", self.name)) {
                        let dir = entry.path().join("src");
                        if dir.exists() { let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755)); }
                    }
                }
            }
        }
    }
    let f = Fixture::new(false);
    let protected = f.request.join("src");
    fs::set_permissions(&protected, fs::Permissions::from_mode(0o555)).unwrap();
    let _restore = Restore { parent: f.repo.path.clone(), name: "request-folder".into() };
    let probe = protected.join("permission-probe");
    if fs::write(&probe, b"probe").is_ok() {
        fs::remove_file(probe).unwrap();
        eprintln!("skipped: the read-only directory is writable (running as root?)");
        return;
    }
    let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap()]);
    let text = stdout(&out);
    let report = json::check(out, "folder", 0, "removed");
    assert!(text.contains("\"set_aside_left\":{"), "{text}");
    let object = report.object("set_aside_left");
    let field = |key: &str| match &object.iter().find(|(k, _)| k == key).unwrap().1 {
        json::Value::Text(s) => s.as_str(), other => panic!("{key}: {other:?}"),
    };
    let path = field("path").to_string();
    let why = field("why");
    assert!(!why.is_empty());
    assert!(report.lines().lines().any(|line| line == format!("its files set aside at {path} were not all deleted: {why}")));
    assert_eq!(report.text("next"), "ccwuji sweep");
    assert!(!f.request.exists());
    assert!(Path::new(&path).exists());
    let out = f.run(&f.repo.path, &["sweep"]);
    let text = stdout(&out);
    let report = json::read(out, "sweep", 0);
    assert!(text.contains("\"set_aside\":[]"), "{text}");
    assert!(text.contains("\"set_aside_left\":[{"), "{text}");
    let left = report.items("set_aside_left");
    assert_eq!(left.len(), 1);
    let json::Value::Object(fields) = &left[0] else { panic!("{left:?}") };
    assert!(fields.contains(&("path".into(), json::Value::Text(path.clone()))));
    let why = match &fields.iter().find(|(key, _)| key == "why").unwrap().1 {
        json::Value::Text(why) => why, other => panic!("why: {other:?}"),
    };
    assert!(!why.is_empty());
    assert!(report.lines().lines().any(|line| line == format!("left files set aside at {path}: {why}")));
    fs::set_permissions(Path::new(&path).join("src"), fs::Permissions::from_mode(0o755)).unwrap();
    let out = f.run(&f.repo.path, &["sweep"]);
    let text = stdout(&out);
    let report = json::read(out, "sweep", 0);
    assert!(text.contains("\"set_aside_left\":[]"), "{text}");
    assert_eq!(report.strings("set_aside"), std::slice::from_ref(&path));
    assert!(report.lines().lines().any(|line| line == format!("deleted files set aside at {path}")));
    assert!(!Path::new(&path).exists());
    f.assert_clean(&f.request);
}
