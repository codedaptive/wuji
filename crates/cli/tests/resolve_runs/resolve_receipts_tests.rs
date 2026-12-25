// codechi:test rit
use crate::{objects::{set_request, set_zone}, paused::Paused, support::{write_fixture_rule, Fixture}};
use std::fs;
use wuji_api::GitRepo;

fn resolve_receipt_case(json_output: bool) {
    let f = Fixture::new();
    let mut config = f.init_args.clone();
    config.root_files.push("check.receipt".into());
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    let base = f.base.clone();
    let first = f.commit(&base, &[("src/file", b"request code\n")], "request code\n");
    let last = f.commit(&first, &[("check.receipt", b"request\n")], "request receipt\n");
    set_request(&f, &last);
    let zone = f.commit(&base, &[("src/file", b"zone code\n"), ("check.receipt", b"zone\n")], "zone work\n");
    set_zone(&f, &zone);
    let paused = Paused::start(f, &base, &first);
    paused.first();
    assert!(String::from_utf8(fs::read(paused.f.request.join("src/file")).unwrap()).unwrap().contains("<<<<<<<"));
    paused.f.write("src/file", b"resolved code\n");
    if json_output {
        let report = paused.f.report(&["--json", "resolve"], "resolve", 0, "rebased");
        assert_eq!(report.strings("settled"), &["check.receipt"]);
        assert!(report.strings("lines").iter().any(|line| line == "settled 1 receipt paths to zone"));
    } else {
        let output = paused.f.app(&["resolve"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to zone"));
    }
    assert!(!paused.state.exists());
    assert_eq!(paused.f.blob(&paused.f.head(), "check.receipt"), b"zone\n");
    assert_eq!(paused.f.blob(&paused.f.head(), "src/file"), b"resolved code\n");
}

macro_rules! rows {
    ($($name:ident => $json:expr),* $(,)?) => {$ (#[test] fn $name() { resolve_receipt_case($json); })*};
}
rows! { resolve_receipts_json => true, resolve_receipts_text => false }
