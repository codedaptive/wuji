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
