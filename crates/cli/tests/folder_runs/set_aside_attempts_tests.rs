use super::set_aside_support::{stdout, Fixture};
use crate::json;

#[test]
fn set_aside_keep_clean() {
    let f = Fixture::new(false);
    f.attempts();
    let out = f.run(&f.request, &["folder", "keep", "2"]);
    let text = stdout(&out);
    json::check(out, "folder", 0, "kept");
    for n in 1..=2 { f.assert_clean(&f.tries.join(format!("try-{n}"))); }
    assert_eq!(std::fs::read(f.request.join("src/file")).unwrap(), b"attempt 2\n");
    assert!(text.contains("\"set_aside_left\":[]"), "{text}");
}

#[test]
fn set_aside_drop_clean() {
    let f = Fixture::new(false);
    f.attempts();
    let out = f.run(&f.request, &["folder", "drop"]);
    let text = stdout(&out);
    json::check(out, "folder", 0, "dropped");
    for n in 1..=2 { f.assert_clean(&f.tries.join(format!("try-{n}"))); }
    assert!(text.contains("\"set_aside_left\":[]"), "{text}");
}

#[cfg(unix)]
#[test]
fn set_aside_drop_failed_deletion() {
    use std::{fs, os::unix::fs::PermissionsExt};
    struct Restore(std::path::PathBuf);
    impl Drop for Restore {
        fn drop(&mut self) {
            if let Ok(entries) = fs::read_dir(&self.0) {
                for entry in entries.flatten() {
                    let dir = entry.path().join("src");
                    if dir.exists() { let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755)); }
                }
            }
        }
    }
    let f = Fixture::new(false);
    f.attempts();
    let protected = f.tries.join("try-1/src");
    fs::set_permissions(&protected, fs::Permissions::from_mode(0o555)).unwrap();
    let _restore = Restore(f.tries.clone());
    let probe = protected.join("permission-probe");
    if fs::write(&probe, b"probe").is_ok() {
        fs::remove_file(probe).unwrap();
        eprintln!("skipped: the read-only directory is writable (running as root?)");
        return;
    }
    let out = f.run(&f.request, &["folder", "drop"]);
    let text = stdout(&out);
    let report = json::check(out, "folder", 0, "dropped");
    assert!(text.contains("\"set_aside_left\":[{"), "{text}");
    let items = report.items("set_aside_left");
    assert_eq!(items.len(), 1);
    let json::Value::Object(fields) = &items[0] else { panic!("{items:?}") };
    let field = |key: &str| match &fields.iter().find(|(k, _)| k == key).unwrap().1 {
        json::Value::Text(s) => s.as_str(), other => panic!("{key}: {other:?}"),
    };
    let (path, why) = (field("path"), field("why"));
    assert!(!why.is_empty());
    assert!(report.lines().lines().any(|line| line == format!("its files set aside at {path} were not all deleted: {why}")));
    assert_eq!(report.text("next"), "ccwuji sweep");
    assert!(!f.tries.join("try-1").exists());
    assert!(std::path::Path::new(path).exists());
}
