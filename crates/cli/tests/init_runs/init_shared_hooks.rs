// codechi:test rit
use std::fs;

use crate::{json::{self, Value}, support::Fixture};
use testkit::{raw_git, RawGitOpts};
use wuji_api::GitRepo;

#[test]
fn init_shared_hooks_reports_global_config_or_null() {
    let mut failures = Vec::new();
    for shared in [true, false] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let root = wuji_types::git_path(&f.root.canonicalize().unwrap());
            let folder = root.join("shared-hooks");
            fs::create_dir(&folder).unwrap();
            let folder = wuji_types::git_path(&folder.canonicalize().unwrap());
            let global = root.join("global-config");
            raw_git(&root, &["config", "--file", global.to_str().unwrap(), "core.hooksPath", folder.to_str().unwrap()], &RawGitOpts::default());
            let global = wuji_types::git_path(&global.canonicalize().unwrap());
            let mut cmd = f.command(f.git.repo(), &[
                "--json", "--actor", "test", "init", "--", "--replace", "--origin", "main",
                "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub",
                "--root-file", "shared-check.txt",
            ]);
            if shared { cmd.env("GIT_CONFIG_GLOBAL", &global); }
            let report = json::read(cmd.output().unwrap(), "init", 0);
            let warning = format!("core.hooksPath is set in the global git config ({}), shared with other repositories: ccwuji guard install will refuse it; ccwuji guard status says how to give this repository its own", global.display());
            if shared {
                assert_eq!(report.strings("lines").last().unwrap(), &warning);
                let fields = report.object("shared_hooks");
                let expected = [
                    ("hooks_path".into(), Value::Text(folder.to_str().unwrap().into())),
                    ("scope".into(), Value::Text("global".into())),
                    ("origin".into(), Value::Text(global.to_str().unwrap().into())),
                ];
                assert_eq!(fields.len(), expected.len());
                for field in expected { assert!(fields.contains(&field), "missing {field:?}: {fields:?}"); }
            } else {
                assert!(report.is_null("shared_hooks"));
                assert!(!report.strings("lines").contains(&warning));
            }
            assert!(fs::read_to_string(f.common.join("wuji/config.json")).unwrap().contains("shared-check.txt"));
        });
        if result.is_err() { failures.push(if shared { "global" } else { "none" }); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
