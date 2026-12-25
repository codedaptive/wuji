// codechi:test rit
use wuji_api::GitRepo;
use crate::fixture::repo;
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind, path::PathBuf};
use testkit::{raw_git, test_child};
use wuji_types::ConfigScope;

#[test]
fn hooks_path_setting() {
    let mut failed = Vec::new();
    for name in ["unset", "local", "worktree", "empty", "system", "global", "local-over-global"] {
        let result = catch_unwind(|| {
            let home = repo();
            let config = home.path.join("external-config");
            fs::write(&config, "[core]\n\thooksPath = external-hooks\n").unwrap();
            let mut child = test_child("hooks_path_setting::worker").unwrap();
            child.env("HOME", &home.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env_remove("GIT_CONFIG_SYSTEM")
                .env("SETTING_CASE", name)
                .env("SETTING_CONFIG", &config);
            if name == "system" {
                child.env_remove("GIT_CONFIG_NOSYSTEM").env("GIT_CONFIG_SYSTEM", &config);
            }
            if name == "global" || name == "local-over-global" {
                child.env("GIT_CONFIG_GLOBAL", &config);
            }
            let output = child.output().unwrap();
            assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;"),
                "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let name = std::env::var("SETTING_CASE").unwrap();
    let r = repo();
    let external = PathBuf::from(std::env::var_os("SETTING_CONFIG").unwrap());
    let local = r.path.join(".git/config");
    let worktree = r.path.join(".git/config.worktree");
    let expected = match name.as_str() {
        "unset" => None,
        "local" | "local-over-global" => {
            raw_git(&r.git.repo(), &["config", "--local", "core.hooksPath", "local-hooks"], &raw_opts());
            Some(("local-hooks", ConfigScope::Local, local))
        }
        "empty" => {
            raw_git(&r.git.repo(), &["config", "--local", "core.hooksPath", ""], &raw_opts());
            Some(("", ConfigScope::Local, local))
        }
        "worktree" => {
            raw_git(&r.git.repo(), &["config", "--local", "extensions.worktreeConfig", "true"], &raw_opts());
            raw_git(&r.git.repo(), &["config", "--worktree", "core.hooksPath", "worktree-hooks"], &raw_opts());
            Some(("worktree-hooks", ConfigScope::Worktree, worktree))
        }
        "system" => Some(("external-hooks", ConfigScope::System, external)),
        "global" => Some(("external-hooks", ConfigScope::Global, external)),
        other => panic!("unknown case {other}"),
    };
    let actual = r.git.hooks_path_setting().unwrap();
    match expected {
        None => assert!(actual.is_none(), "{actual:?}"),
        Some((value, scope, origin)) => {
            let actual = actual.expect("expected a hooks path setting");
            assert_eq!(actual.value, value);
            assert_eq!(actual.scope, scope);
            assert!(actual.origin.is_absolute(), "{:?}", actual.origin);
            assert_eq!(actual.origin.canonicalize().unwrap(), origin.canonicalize().unwrap());
        }
    }
}
