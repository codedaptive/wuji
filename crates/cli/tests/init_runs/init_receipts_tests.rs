// codechi:test rit
use std::fs;

use crate::{json, support::Fixture};
use wuji_api::GitRepo;

#[test]
fn init_receipts_cases() {
    let mut failures = Vec::new();
    for case in ["write", "repeat", "replace", "empty", "conflict", "different", "different-replace", "unset"] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let config_path = f.common.join("wuji/config.json");
            let base = [
                "--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration",
                "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--save-refuse", "secret",
            ];
            let run = |extra: &[&str]| {
                let mut args = base.to_vec();
                args.extend_from_slice(extra);
                f.command(f.git.repo(), &args).output().unwrap()
            };
            if case == "conflict" {
                assert_eq!(run(&["--receipts", "a", "--receipts-none"]).status.code(), Some(2), "{case}");
                return;
            }
            if case == "unset" {
                json::read(run(&["--replace"]), "init", 0);
                let config = fs::read_to_string(&config_path).unwrap();
                assert!(!config.contains("\"receipts\":"), "{case}: {config}");
                return;
            }
            let initial = run(&[
                "--replace", "--receipts", "validation/jin/**", "--receipts", "*.receipt",
            ]);
            assert_eq!(initial.status.code(), Some(0), "{case}");
            json::read(initial, "init", 0);
            let before = fs::read_to_string(&config_path).unwrap();
            assert!(
                before.contains("\"save_refuse\":[\"secret\"],\"receipts\":[\"validation/jin/**\",\"*.receipt\"]"),
                "{case}: {before}"
            );
            match case {
                "write" => {}
                "repeat" => {
                    json::check(run(&[]), "init", 0, "already-done");
                    assert_eq!(fs::read_to_string(&config_path).unwrap(), before, "{case}");
                }
                "replace" => {
                    json::check(run(&["--replace", "--root-file", "other.txt"]), "init", 0, "replaced");
                    let config = fs::read_to_string(&config_path).unwrap();
                    assert!(config.contains("\"receipts\":[\"validation/jin/**\",\"*.receipt\"]"), "{case}: {config}");
                    assert!(config.contains("\"other.txt\""), "{case}: {config}");
                }
                "empty" => {
                    json::check(run(&["--replace", "--receipts-none"]), "init", 0, "replaced");
                    let config = fs::read_to_string(&config_path).unwrap();
                    assert!(config.contains("\"receipts\":[]"), "{case}: {config}");
                }
                "different" => {
                    let report = json::read(run(&["--receipts", "different"]), "init", 3);
                    assert!(report.lines().split(|c: char| !c.is_alphanumeric() && c != '_').any(|s| s == "receipts"));
                    assert_eq!(fs::read_to_string(&config_path).unwrap(), before, "{case}");
                }
                "different-replace" => {
                    json::check(run(&["--replace", "--receipts", "different"]), "init", 0, "replaced");
                    let config = fs::read_to_string(&config_path).unwrap();
                    assert!(config.contains("\"receipts\":[\"different\"]"), "{case}: {config}");
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
