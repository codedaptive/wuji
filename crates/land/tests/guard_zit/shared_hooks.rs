// codechi:test rit
//! check_hooks_path and guard_status under a global or system config set only on a child test process: rows global,
//! system, local, relative and relative-global, each answering Shared, Passes or Relative and writing nothing.

use gitio::{ConfigScope, Git};
use land::{check_hooks_path, guard_status, HooksPathError, SharedHooksPath};
use std::{fs, panic::catch_unwind, path::{Path, PathBuf}};
use testkit::{raw_git, test_child, RawGitOpts, TestRepo};

#[test]
fn shared_hooks_folder() {
    let mut failed = Vec::new();
    for name in ["global", "system", "local", "relative", "relative-global"] {
        let result = catch_unwind(|| {
            let home = TestRepo::new().unwrap();
            let config = home.path.join("external-config");
            let shared = home.path.join("shared-hooks");
            fs::create_dir(&shared).unwrap();
            let value = if name == "relative-global" { "myhooks" } else { shared.to_str().unwrap() };
            fs::write(&config, format!("[core]\n\thooksPath = {value}\n")).unwrap();
            let mut child = test_child("shared_hooks::worker").unwrap();
            child.env("HOME", &home.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env_remove("GIT_CONFIG_SYSTEM")
                .env("SHARED_HOOKS_CASE", name)
                .env("SHARED_HOOKS_CONFIG", &config)
                .env("SHARED_HOOKS_FOLDER", &shared);
            if name == "system" {
                child.env_remove("GIT_CONFIG_NOSYSTEM").env("GIT_CONFIG_SYSTEM", &config);
            }
            if name == "global" || name == "relative-global" {
                child.env("GIT_CONFIG_GLOBAL", &config);
            }
            let output = child.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            // A worker name that matched nothing would also exit 0: require that the worker ran.
            assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}",
                String::from_utf8_lossy(&output.stderr));
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

fn assert_shared(actual: SharedHooksPath, scope: ConfigScope, config: &Path, shared: &Path) {
    assert_eq!(actual.value, shared);
    assert_eq!(actual.scope, scope);
    assert!(actual.origin.is_absolute());
    assert_eq!(actual.origin.canonicalize().unwrap(), config.canonicalize().unwrap());
    assert_eq!(actual.folder.canonicalize().unwrap(), shared.canonicalize().unwrap());
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let name = std::env::var("SHARED_HOOKS_CASE").unwrap();
    let config = PathBuf::from(std::env::var_os("SHARED_HOOKS_CONFIG").unwrap());
    let shared = PathBuf::from(std::env::var_os("SHARED_HOOKS_FOLDER").unwrap());
    let repo = TestRepo::new().unwrap();
    let git = Git::new(&repo.path);
    if name == "local" || name == "relative" {
        let value = if name == "local" { shared.to_str().unwrap() } else { "myhooks" };
        raw_git(&repo.path, &["config", "--local", "core.hooksPath", value], &RawGitOpts::default());
    }
    let result = check_hooks_path(&git);
    let status = guard_status(&git).unwrap();
    match name.as_str() {
        "global" | "system" => {
            let scope = if name == "global" { ConfigScope::Global } else { ConfigScope::System };
            match result {
                Err(HooksPathError::Shared { value, scope: actual_scope, origin, folder }) => {
                    assert_shared(SharedHooksPath { value, scope: actual_scope, origin, folder }, scope, &config, &shared);
                }
                other => panic!("expected Shared, got {other:?}"),
            }
            assert_shared(status.shared.unwrap(), scope, &config, &shared);
            assert_eq!(status.relative, None);
        }
        "local" => {
            assert!(result.is_ok(), "{result:?}");
            assert_eq!(status.shared, None);
            assert_eq!(status.relative, None);
        }
        "relative" | "relative-global" => {
            assert!(matches!(result, Err(HooksPathError::Relative { value }) if value == Path::new("myhooks")));
            assert_eq!(status.shared, None);
            assert_eq!(status.relative, Some(PathBuf::from("myhooks")));
        }
        other => panic!("unknown case {other}"),
    }
    assert_eq!(fs::read_dir(&shared).unwrap().count(), 0);
    for hook in ["reference-transaction", "pre-push"] {
        assert!(!repo.path.join(".git/hooks").join(hook).exists());
    }
    assert!(!repo.path.join(".git/wuji").exists());
}
