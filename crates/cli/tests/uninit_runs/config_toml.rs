// codechi:test zit
use std::{fs, path::Path};
use crate::support::raw;
use super::uninit::{initialized, run};
use wuji_api::GitRepo;

const LEGACY: &[u8] = b"[merge.union_tables]\n\"jin.toml\" = \"check\"\n";
const DIFFERENT: &[u8] = b"[merge.union_tables]\n\"jin.toml\" = \"other\"\n";

#[test]
fn configured_uninit_conflicting_tomls_keeps_state() {
    let f = initialized();
    let old = f.common.join("wuji/config.toml");
    let new = f.common.join(".code-chi/wuji.toml");
    fs::create_dir_all(new.parent().unwrap()).unwrap();
    fs::write(&old, LEGACY).unwrap();
    fs::write(&new, DIFFERENT).unwrap();
    let protected = ["wuji/config.json", "wuji/guard.json", "hooks/reference-transaction", "hooks/pre-push"];
    let before = protected.map(|path| fs::read(f.common.join(path)).unwrap());
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 2, "bad-config");
    let (target, legacy) = report.strings("lines").iter()
        .find_map(|line| line.split_once(": merge.union_tables differs from "))
        .unwrap_or_else(|| panic!("{}", report.lines()));
    assert_eq!(Path::new(target), new.as_path());
    assert_eq!(Path::new(legacy), old.as_path());
    assert_eq!(fs::read(old).unwrap(), LEGACY);
    assert_eq!(fs::read(new).unwrap(), DIFFERENT);
    assert_eq!(protected.map(|path| fs::read(f.common.join(path)).unwrap()), before);
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
}

#[test]
fn configured_uninit_bad_json_config_keeps_state() {
    let f = initialized();
    let config = f.common.join("wuji/config.json");
    fs::write(&config, b"not json").unwrap();
    let protected = ["wuji/config.json", "wuji/guard.json", "hooks/reference-transaction", "hooks/pre-push"];
    let before = protected.map(|path| fs::read(f.common.join(path)).unwrap());
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let report = run(&f, f.git.repo(), &["uninit"], "uninit", 2, "bad-config");
    let (named, _) = report.strings("lines").iter()
        .find_map(|line| line.split_once(" is not a Wuji config: "))
        .unwrap_or_else(|| panic!("{}", report.lines()));
    assert_eq!(Path::new(named), config.as_path());
    assert_eq!(protected.map(|path| fs::read(f.common.join(path)).unwrap()), before);
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
}

#[test]
fn configured_uninit_removes_state_with_only_legacy_toml() {
    let f = initialized();
    let old = f.common.join("wuji/config.toml");
    let new = f.common.join(".code-chi/wuji.toml");
    fs::write(&old, LEGACY).unwrap();
    assert!(!new.exists());
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "removed");
    assert!(!f.common.join("wuji").exists());
    assert!(!new.exists());
}

#[cfg(unix)]
#[test]
fn configured_uninit_finishes_state_before_current_toml_removal_failure() {
    use std::{os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
    struct Restore(PathBuf, fs::Permissions);
    impl Drop for Restore {
        fn drop(&mut self) { fs::set_permissions(&self.0, self.1.clone()).unwrap(); }
    }

    let f = initialized();
    let dir = f.common.join(".code-chi");
    fs::create_dir_all(&dir).unwrap();
    let toml = dir.join("wuji.toml");
    let sibling = dir.join("other.toml");
    fs::write(&toml, LEGACY).unwrap();
    fs::write(&sibling, b"other product\n").unwrap();
    let restore = Restore(dir.clone(), fs::metadata(&dir).unwrap().permissions());
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = dir.join("permission-probe");
    let access = fs::OpenOptions::new().write(true).create_new(true).open(&probe);
    if access.is_ok() {
        fs::remove_file(&probe).unwrap();
        drop(restore);
        let uid = Command::new("id").arg("-u").output().unwrap();
        assert!(uid.status.success());
        assert_eq!(uid.stdout, b"0\n", "non-root can write to a non-writable directory");
        eprintln!("permission case skipped: root bypasses directory permissions");
        return;
    }
    let error = access.unwrap_err();
    let output = super::uninit::command(&f, f.git.repo(), &["--json", "--actor", "test", "uninit"]);
    assert!(!f.common.join("wuji").exists());
    drop(restore);
    assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    let report = crate::json::check(output, "uninit", 5, "failed");
    assert!(report.strings("lines").contains(&format!("{} is left in Wuji's state", toml.display())));
    let counted = report.strings("lines").iter().find(|line| line.starts_with("removed the guard's ")).unwrap();
    let mut counts = counted.strip_prefix("removed the guard's ").unwrap();
    for suffix in [" hooks, ", " folders, ", " branches and ", " hidden refs"] {
        let (number, rest) = counts.split_once(suffix).unwrap();
        number.parse::<usize>().unwrap();
        counts = rest;
    }
    assert!(counts.is_empty(), "{counted}");
    assert!(!counted.contains("and Wuji's state"), "{counted}");
    assert_eq!(fs::read(&toml).unwrap(), LEGACY);
    assert_eq!(fs::read(&sibling).unwrap(), b"other product\n");
    assert!(!f.common.join("wuji").exists());
    run(&f, f.git.repo(), &["uninit"], "uninit", 0, "nothing");
    assert!(!toml.exists());
    assert!(!f.common.join("wuji").exists());
    assert_eq!(fs::read(sibling).unwrap(), b"other product\n");
}
