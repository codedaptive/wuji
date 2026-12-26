// codechi:test zit
use std::fs;
use crate::{json::check, support::Fixture};
use wuji_api::GitRepo;

#[test]
fn checkout_resolve_checks_snapshot_ref_names() {
    for (branch, invalid, exit, outcome) in [
        ("work-x", true, 5, "failed"),
        ("feature/x", false, 0, "nothing-to-resolve"),
    ] {
        let f = Fixture::new();
        let path = f.root.join("checkout");
        check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", path.to_str().unwrap(), "--parent", "main", "--branch", branch, "--paths", "src"]).output().unwrap(), "folder", 0, "made");
        if invalid {
            let record = f.git.git_dir(&path).unwrap().join("wuji-folder.json");
            let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
            value["branch"] = "refs/heads/work..x".into();
            fs::write(record, serde_json::to_vec(&value).unwrap()).unwrap();
        }
        let before = f.log();
        let report = check(f.command(&path, &["--json", "resolve"]).output().unwrap(), "resolve", exit, outcome);
        if invalid {
            assert_eq!(report.strings("lines"), &["refs/wuji/checkout-snap/work..x is not a valid ref name"]);
            assert_eq!(report.text("next"), "repeat the same command");
            assert_eq!(f.log(), before);
        } else {
            assert!(!report.lines().contains("is not a valid ref name"), "{branch}");
        }
    }
}
