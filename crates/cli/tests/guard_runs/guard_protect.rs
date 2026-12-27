// codechi:test rit
use std::fs;

use wuji_api::GitRepo;
use wuji_types::{parse_json, JsonValue};

use crate::guard_host_env::GuardHostEnv;
use crate::{json, support::Fixture};

#[test]
fn wo_cli_promote_guard_protected_branches() {
    let f = Fixture::plain();
    let run = |args: &[&str]| f.command(f.git.repo(), args).envs(GuardHostEnv).output().unwrap();
    let install = run(&["guard", "install", "--protect", "candidate", "--protect", "release", "--actor", "a", "--json"]);
    json::read(install, "guard", 0);

    let config = fs::read_to_string(f.common.join("wuji/guard.json")).unwrap();
    let JsonValue::Object(fields) = parse_json(&config).unwrap() else { panic!("guard.json is not an object") };
    assert_eq!(fields.iter().find(|(key, _)| key == "protected").map(|(_, value)| value), Some(&JsonValue::Array(vec![
        JsonValue::String("candidate".into()), JsonValue::String("release".into()),
    ])));

    let status = || run(&["guard", "status", "--actor", "a", "--json"]);
    assert_eq!(json::read(status(), "guard", 0).strings("protected"), ["candidate", "release"]);
    let plain = run(&["guard", "status", "--actor", "a"]);
    assert_eq!(plain.status.code(), Some(0), "{plain:?}");
    assert!(String::from_utf8(plain.stdout).unwrap().lines().any(|line| line == "protected branches: candidate, release"));

    let repeat = run(&["guard", "install", "--actor", "a"]);
    assert_eq!(repeat.status.code(), Some(0), "{repeat:?}");
    assert_eq!(json::read(status(), "guard", 0).strings("protected"), ["candidate", "release"]);
    let clear = run(&["guard", "install", "--protect-none", "--actor", "a"]);
    assert_eq!(clear.status.code(), Some(0), "{clear:?}");
    assert!(json::read(status(), "guard", 0).strings("protected").is_empty());
}
