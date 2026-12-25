use std::fs;
use wuji_api::GitRepo;
use crate::{json, support::Fixture};

#[test]
fn init_checkpoint_remote_cases() {
    let mut failures = Vec::new();
    for case in ["write", "repeat", "different", "replace", "dashed"] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let config_path = f.common.join("wuji/config.json");
            let base = ["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt"];
            let run = |extra: &[&str]| {
                let mut args = base.to_vec();
                args.extend_from_slice(extra);
                f.command(f.git.repo(), &args).output().unwrap()
            };
            if case == "dashed" {
                assert_eq!(run(&["--checkpoint-remote", "-x"]).status.code(), Some(2));
                return;
            }
            json::check(run(&["--replace"]), "init", 0, "replaced");
            json::check(run(&["--checkpoint-remote", "cloud"]), "init", 0, "written");
            let before = fs::read_to_string(&config_path).unwrap();
            assert!(before.contains("\"checkpoint_remote\":\"cloud\""));
            match case {
                "write" => {}
                "repeat" => {
                    json::check(run(&[]), "init", 0, "already-done");
                    assert_eq!(fs::read_to_string(&config_path).unwrap(), before);
                }
                "different" => {
                    let report = json::read(run(&["--checkpoint-remote", "backup"]), "init", 3);
                    assert!(report.lines().split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "checkpoint_remote"));
                    assert_eq!(fs::read_to_string(&config_path).unwrap(), before);
                }
                "replace" => {
                    json::check(run(&["--checkpoint-remote", "backup", "--replace"]), "init", 0, "replaced");
                    assert!(fs::read_to_string(&config_path).unwrap().contains("\"checkpoint_remote\":\"backup\""));
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
