// codechi:test rit
use crate::{json, support::{fixture_partners::Partners, raw, write, write_fixture_rule, Config, ZoneConfig, REQUEST}};
use std::collections::BTreeMap;
use wuji_api::GitRepo;

fn release_receipt_case(json_output: bool) {
    let f = Partners::new();
    let config = Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([
            ("core".into(), ZoneConfig { paths: vec!["src/core".into()] }),
            ("web".into(), ZoneConfig { paths: vec!["web".into()] }),
        ]),
        root_files: vec!["Cargo.toml".into(), "check.receipt".into()], build_dirs: vec![],
        cap_bytes: wuji_types::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None,
    };
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    let base = f.advance("refs/heads/zone/core", &[("check.receipt", b"zone\n")]);
    raw(&f.git, &["update-ref", "refs/heads/zone/web", base.as_str()]);
    f.advance("refs/heads/zone/web", &[("web/w.txt", b"partner work\n"), ("check.receipt", b"partner\n")]);
    let path = f.request.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", path, "--paths", "src/core", "web", "--with", "web"]), "folder", 0, "made");
    write(&f.request, "check.receipt", b"request\n");
    json::check(f.command(&f.request, &["--json", "save", "request receipt"]), "save", 0, "saved");
    if json_output {
        let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 0, "released");
        assert_eq!(report.strings("settled"), &["check.receipt"]);
        assert!(report.strings("lines").iter().any(|line| line == "settled 1 receipt paths to zone"));
    } else {
        let output = f.command(&f.repo.path, &["--actor", "harness", "folder", "release", path]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to zone"));
    }
    assert_eq!(raw(&f.git, &["show", &format!("{}:check.receipt", f.tip(REQUEST))]), b"zone\n");
}

macro_rules! rows {
    ($($name:ident => $json:expr),* $(,)?) => {$ (#[test] fn $name() { release_receipt_case($json); })*};
}
rows! { release_receipts_json => true, release_receipts_text => false }

#[test]
fn release_receipts_empty_without_partners() {
    let f = Partners::new();
    json::check(f.cut(&[]), "folder", 0, "made");
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", f.request.to_str().unwrap()]), "folder", 0, "not-on-partners");
    assert!(report.strings("settled").is_empty());
}
