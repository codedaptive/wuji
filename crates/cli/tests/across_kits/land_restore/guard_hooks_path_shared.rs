// codechi:test rit
use gitio::Git;
use land::{check_hooks_path, guard_status};
use std::{fs, panic::catch_unwind, path::{Path, PathBuf}};
use testkit::{raw_git, test_child, RawGitOpts, TestRepo};
use wuji_system::System;
use wuji_types::{ConfigScope, HooksPathError, SharedHooksPath};

fn run_row(name: &str) {
    let home = TestRepo::new().unwrap();
    let config = home.path.join("external-config");
    let shared = home.path.join("shared-hooks");
    fs::create_dir(&shared).unwrap();
    let value = if name == "relative-global" { "myhooks" } else { shared.to_str().unwrap() };
    raw_git(
        &home.path,
        &["config", "--file", config.to_str().unwrap(), "core.hooksPath", value],
        &RawGitOpts::default(),
    );
    let mut child = test_child("land_restore::guard_hooks_path_shared::shared_hooks_worker").unwrap();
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
    assert!(output.status.success() && stdout.contains("1 passed"), "{stdout}{}",
        String::from_utf8_lossy(&output.stderr));
}

#[test]
fn shared_hooks_folder() {
    let failed: Vec<_> = ["global", "system", "local", "relative", "relative-global"]
        .into_iter()
        .filter(|name| catch_unwind(|| run_row(name)).is_err())
        .collect();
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
fn shared_hooks_worker() {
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
    let status = guard_status(&git, &System).unwrap();
    match name.as_str() {
        "global" | "system" => {
            let scope = if name == "global" { ConfigScope::Global } else { ConfigScope::System };
            match result {
                Err(HooksPathError::Shared { value, scope: actual_scope, origin, folder }) => {
                    let answer = SharedHooksPath { value, scope: actual_scope, origin, folder };
                    assert_shared(answer, scope, &config, &shared);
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
            assert!(matches!(&result, Err(HooksPathError::Relative { value }) if value == Path::new("myhooks")),
                "{result:?}");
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
