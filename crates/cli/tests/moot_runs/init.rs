// codechi:test rit
use crate::support::Fixture;
use std::{fs, process::Output};
use wuji_api::GitRepo;

pub(crate) fn init(f: &Fixture, extra: &[&str]) -> Output {
    let mut args = vec![
        "--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration",
        "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--build-dir", "d/",
        "--floor-bytes", "0", "--require-none",
    ];
    args.extend_from_slice(extra);
    f.command(f.git.repo(), &args).output().unwrap()
}

fn writes_mode(flag: &str, value: &str) {
    let f = Fixture::new();
    let out = init(&f, &["--replace", flag]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let config = fs::read_to_string(f.common.join("wuji/config.json")).unwrap();
    assert!(config.contains(&format!("\"moot\":{value}")), "{config}");
    let repeat = init(&f, &[]);
    assert_eq!(repeat.status.code(), Some(0), "{repeat:?}");
    assert_eq!(fs::read_to_string(f.common.join("wuji/config.json")).unwrap(), config);
}

macro_rules! mode_case {
    ($name:ident, $flag:literal, $value:literal) => {
        #[test]
        fn $name() { writes_mode($flag, $value); }
    };
}
mode_case!(moot_on_written_and_retained, "--moot", "true");
mode_case!(moot_off_written_and_retained, "--moot-off", "false");

#[test]
fn moot_off_writes_when_key_is_absent() {
    let f = Fixture::new();
    let setup = init(&f, &["--replace"]);
    assert_eq!(setup.status.code(), Some(0), "{setup:?}");
    let path = f.common.join("wuji/config.json");
    let config = fs::read_to_string(&path).unwrap();
    assert!(!config.contains("\"moot\""), "{config}");
    crate::json::check(init(&f, &["--moot-off"]), "init", 0, "written");
    let config = fs::read_to_string(&path).unwrap();
    assert!(config.contains("\"moot\":false"), "{config}");
}

#[test]
fn mutually_exclusive_moot_flags_name_both() {
    let f = Fixture::new();
    let out = init(&f, &["--moot", "--moot-off"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let words: Vec<_> = text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').collect();
    assert!(words.contains(&"--moot") && words.contains(&"--moot-off"), "{text}");
}
