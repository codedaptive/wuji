// codechi:test rit
use crate::{json, support::{fixture_partners::Partners, raw, write_fixture_rule, Config, ZoneConfig}};
use std::{collections::BTreeMap, fs};
use wuji_api::GitRepo;

fn fixture() -> Partners {
    let f = Partners::new();
    let config = Config {
        origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into(),
        zones: BTreeMap::from([
            ("core".into(), ZoneConfig { paths: vec!["src/core".into()] }),
            ("web".into(), ZoneConfig { paths: vec!["web".into()] }),
            ("api".into(), ZoneConfig { paths: vec!["api".into()] }),
        ]),
        root_files: vec!["Cargo.toml".into(), "check.receipt".into()], build_dirs: vec![],
        cap_bytes: wuji_types::DEFAULT_SIZE_CAP, floor_bytes: 0, formatter: None,
    };
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    let base = f.advance("refs/heads/zone/core", &[("check.receipt", b"zone\n")]);
    for branch in ["refs/heads/zone/web", "refs/heads/zone/api"] {
        raw(&f.git, &["update-ref", branch, base.as_str()]);
    }
    f.advance("refs/heads/zone/web", &[("web/w.txt", b"web work\n"), ("check.receipt", b"web\n")]);
    f.advance("refs/heads/zone/api", &[("api/a.txt", b"api work\n"), ("check.receipt", b"api\n")]);
    f
}

fn partner_receipts_case(refresh: bool, json_output: bool) {
    let f = fixture();
    let folder = if refresh { f.repo.path.join("zone-folder") } else { f.request.clone() };
    let path = folder.to_str().unwrap();
    if refresh {
        json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    }
    let mut args = Vec::new();
    if json_output { args.push("--json"); }
    args.extend(["--actor", "harness", "folder"]);
    if refresh {
        args.extend(["refresh", path]);
    } else {
        args.extend(["request", "core", "task", path, "--paths", "src/core"]);
    }
    args.extend(["--with", "web", "--with", "api"]);
    let output = f.command(&f.repo.path, &args);
    if json_output {
        let report = json::check(output, "folder", 0, if refresh { "refreshed" } else { "made" });
        assert_eq!(report.strings("settled"), &["check.receipt"]);
        assert!(report.strings("lines").iter().any(|line| line == "settled 1 receipt paths to zone"));
    } else {
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to zone"));
    }
    assert_eq!(fs::read(folder.join("check.receipt")).unwrap(), b"zone\n");
}

macro_rules! rows {
    ($($name:ident => ($refresh:expr, $json:expr)),* $(,)?) => {$(#[test] fn $name() { partner_receipts_case($refresh, $json); })*};
}
rows! {
    request_partner_receipts_json => (false, true),
    request_partner_receipts_text => (false, false),
    refresh_partner_receipts_json => (true, true),
    refresh_partner_receipts_text => (true, false),
}
