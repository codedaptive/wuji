// codechi:test rit
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_system::System;
use crate::{json, support::{fixture_partners::{partners, text, Partners}, raw, REQUEST, ZONE}};

#[test]
fn partner_cut_and_repeat() {
    let f = Partners::new();
    let out = f.cut(&["--with", "web"]);
    let body = text(&out);
    let report = json::check(out, "folder", 0, "made");
    let base = f.tip(REQUEST);
    assert_eq!(report.text("base"), base.as_str());
    assert_eq!(f.git.commit_info(&base).unwrap().parents, vec![f.base.clone(), f.web.clone()]);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(base.clone()));
    assert!(body.contains(&partners(&f.web)), "{body}");
    assert!(body.find("\"paths\":").unwrap() < body.find("\"partners\":").unwrap());
    assert!(body.find("\"partners\":").unwrap() < body.find("\"build_output\":").unwrap());
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.base, base);
    assert_eq!(record.partners.len(), 1);
    assert_eq!(record.partners[0].zone, "web");
    assert_eq!(record.partners[0].tip, f.web);
    let again = json::check(f.cut(&["--with", "web"]), "folder", 0, "made");
    assert_eq!(again.text("base"), base.as_str());
    assert_eq!(f.tip(REQUEST), base);
}

#[test]
fn partner_cut_reports_partner_already_in_zone() {
    let f = Partners::new();
    raw(&f.git, &["update-ref", ZONE, f.web.as_str()]);
    let zone = f.advance(ZONE, &[]);
    let out = f.cut(&["--with", "web"]); let body = text(&out);
    let report = json::check(out, "folder", 0, "made");
    assert_eq!(report.text("base"), zone.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");
    assert!(body.contains("\"partners_in_zone\":[\"web\"]"), "{body}");
    assert_eq!(report.strings("partners_in_zone"), &["web"]);
    assert!(body.find("\"partners\":").unwrap() < body.find("\"partners_in_zone\":").unwrap());
}

#[test]
fn partner_cut_conflict_makes_nothing() {
    let f = Partners::new();
    f.advance("refs/heads/zone/core", &[("Cargo.toml", b"core\n")]);
    f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    let report = json::check(f.cut(&["--with", "web"]), "folder", 3, "refused");
    assert_eq!(report.text("partner"), "web");
    assert!(report.strings("files").contains(&"Cargo.toml".to_string()));
    assert!(!f.request.exists());
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), None);
}

macro_rules! refusal {
    ($name:ident, $words:expr, $exit:expr, $outcome:expr) => {
        #[test]
        fn $name() {
            let f = Partners::new();
            json::check(f.cut($words), "folder", $exit, $outcome);
            assert!(!f.request.exists());
            assert_eq!(f.git.read_ref(REQUEST).unwrap(), None);
        }
    };
}
refusal!(partner_cut_self_refused, &["--with", "core"], 2, "usage");
refusal!(partner_cut_duplicate_refused, &["--with", "web", "--with", "web"], 2, "usage");
refusal!(partner_cut_unknown_refused, &["--with", "nosuch"], 3, "refused");
refusal!(adr47_cut_own_request_refused, &["--with", "core/other"], 2, "usage");
refusal!(adr47_cut_duplicate_zone_request_refused, &["--with", "web", "--with", "web/other"], 2, "usage");

#[test]
fn adr47_cut_open_request_and_join_own_commits() {
    let f = Partners::new();
    let web_request = f.repo.path.join("web-request");
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "web", "other", web_request.to_str().unwrap(), "--paths", "web"]), "folder", 0, "made");
    crate::support::write(&web_request, "web/saved", b"partner work\n");
    json::check(f.command(&web_request, &["--json", "save", "partner work"]), "save", 0, "saved");
    let tip = f.tip("refs/heads/req/web/other");
    let out = f.command(&f.repo.path, &["--actor", "harness", "--json", "folder", "request", "core", "task", f.request.to_str().unwrap(), "--paths", "src/core", "web", "--with", "web/other"]);
    let report = json::check(out, "folder", 0, "made");
    let [json::Value::Object(partner)] = report.items("partners") else { panic!("expected one partner") };
    for (key, value) in [("zone", "web"), ("request", "other"), ("tip", tip.as_str())] {
        assert!(partner.contains(&(key.to_string(), json::Value::Text(value.to_string()))));
    }
    assert_eq!(std::fs::read(f.request.join("web/saved")).unwrap(), b"partner work\n");
    let record = std::fs::read_to_string(f.git.git_dir(&f.request).unwrap().join("wuji-folder.json")).unwrap();
    assert!(record.contains(&format!("web/other:{tip}")), "{record}");
    for (path, message) in [("src/core/one", "own one"), ("src/core/two", "own two")] {
        crate::support::write(&f.request, path, message.as_bytes());
        json::check(f.command(&f.request, &["--json", "save", message]), "save", 0, "saved");
    }
    json::check(f.app("join"), "join", 0, "joined");
    for (path, contents) in [("src/core/one", b"own one".as_slice()), ("src/core/two", b"own two".as_slice())] {
        assert_eq!(raw(&f.git, &["show", &format!("{}:{path}", f.zone())]), contents);
    }
    let log = String::from_utf8(raw(&f.git, &["log", "--format=%s", &format!("{}..{}", f.base, f.zone())])).unwrap();
    assert!(log.lines().any(|s| s == "own one"), "{log}");
    assert!(log.lines().any(|s| s == "own two"), "{log}");
}

#[test]
fn adr47_cut_gone_request_as_zone() {
    let f = Partners::new();
    let out = f.cut(&["--with", "web/gone"]);
    let report = json::check(out, "folder", 0, "made");
    assert!(report.lines().contains("partner web/gone read as zone web's tip: joined or gone"));
    let [json::Value::Object(partner)] = report.items("as_zone") else { panic!("expected one fallback") };
    for (key, value) in [("zone", "web"), ("request", "gone"), ("why", "joined or gone")] {
        assert!(partner.contains(&(key.to_string(), json::Value::Text(value.to_string()))));
    }
}
