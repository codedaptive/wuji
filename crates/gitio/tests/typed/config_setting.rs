// codechi:test zit
use wuji_api::GitRepo;
use crate::fixture::repo;
use crate::support::raw_opts;
use std::panic::catch_unwind;
use testkit::{raw_git, test_child};
use wuji_types::ConfigScope;

#[test]
fn config_setting() {
    let mut failed = Vec::new();
    for name in ["name-set", "name-unset", "name-empty", "email-set", "email-unset", "email-empty"] {
        let result = catch_unwind(|| {
            let home = repo();
            let mut child = test_child("config_setting::worker").unwrap();
            child.env("HOME", &home.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env_remove("GIT_CONFIG_SYSTEM")
                .env("SETTING_CASE", name);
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
    let (key, expected) = match name.as_str() {
        "name-set" => ("user.name", Some("Identity Example")),
        "name-unset" => ("user.name", None),
        "name-empty" => ("user.name", Some("")),
        "email-set" => ("user.email", Some("identity@example.invalid")),
        "email-unset" => ("user.email", None),
        "email-empty" => ("user.email", Some("")),
        other => panic!("unknown case {other}"),
    };
    match expected {
        Some(value) => { raw_git(&r.git.repo(), &["config", "--local", key, value], &raw_opts()); }
        None => { raw_git(&r.git.repo(), &["config", "--local", "--unset", key], &raw_opts()); }
    }
    let actual = r.git.config_setting(key).unwrap();
    match expected {
        None => assert!(actual.is_none(), "{actual:?}"),
        Some(value) => {
            let actual = actual.expect("expected a config setting");
            assert_eq!(actual.value, value);
            assert_eq!(actual.scope, ConfigScope::Local);
            assert!(actual.origin.is_absolute(), "{:?}", actual.origin);
            assert_eq!(actual.origin.canonicalize().unwrap(), r.path.join(".git/config").canonicalize().unwrap());
        }
    }
}
