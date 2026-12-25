// codechi:test rit
use crate::{json, support::{raw, write_fixture_rule, Fixture, REQUEST, ZONE}};
use wuji_api::GitRepo;

fn join_receipt_case(json_output: bool) {
    let f = Fixture::new();
    let mut config = f.init_args.clone();
    config.root_files.push("check.receipt".into());
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    let base = f.commit(&f.base, &[("check.receipt", b"base\n")], "receipt base\n");
    let request = f.commit(&base, &[("check.receipt", b"request\n")], "request receipt\n");
    let zone = f.commit(&base, &[("check.receipt", b"zone\n")], "zone receipt\n");
    raw(&f.git, &["update-ref", REQUEST, request.as_str()]);
    raw(&f.local(), &["checkout", "--force", "req/core/task"]);
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    if json_output {
        let report = f.report(&["--json", "join"], "join", 0, "rebased");
        assert_eq!(report.strings("settled"), &["check.receipt"]);
        assert!(report.strings("lines").iter().any(|line| line == "settled 1 receipt paths to zone"));
    } else {
        let output = f.app(&["join"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to zone"));
    }
    assert_eq!(f.blob(&f.head(), "check.receipt"), b"zone\n");
    assert!(!f.local().git_dir(&f.request).unwrap().join("wuji-join.json").exists());
}

macro_rules! rows {
    ($($name:ident => $json:expr),* $(,)?) => {$ (#[test] fn $name() { join_receipt_case($json); })*};
}
rows! { join_receipts_json => true, join_receipts_text => false }

#[test]
fn join_receipts_empty_without_configuration() {
    let f = Fixture::new();
    f.save_topic();
    f.advance_zone(false);
    let report = json::check(f.app(&["--json", "join"]), "join", 0, "rebased");
    assert!(report.strings("settled").is_empty());
}
