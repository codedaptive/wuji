use std::fs;
use crate::{json, support::{fixture_partners::Partners, write, REQUEST}};

#[test]
fn adr47_release_clean_and_repeat() {
    let f = Partners::new();
    f.advance("refs/heads/zone/web", &[("web/partner", b"partner only\n")]);
    let path = f.request.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", path, "--paths", "src/core", "web", "--with", "web"]), "folder", 0, "made");
    assert!(f.request.join("web/partner").exists());
    write(&f.request, "src/core/own", b"own work\n");
    json::check(f.command(&f.request, &["--json", "save", "own work"]), "save", 0, "saved");
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 0, "released");
    assert!(report.lines().contains(&format!("released task from its partners onto {}", f.base)));
    assert_eq!(report.text("next"), "ccwuji join");
    assert!(!f.request.join("web/partner").exists());
    assert_eq!(fs::read(f.request.join("src/core/own")).unwrap(), b"own work\n");
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 0, "not-on-partners");
}

#[test]
fn adr47_release_conflict_keeps_request() {
    let f = Partners::new();
    let path = f.request.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", path, "--paths", "src/core", "web", "--with", "web"]), "folder", 0, "made");
    write(&f.request, "web/w.txt", b"request edits partner line\n");
    json::check(f.command(&f.request, &["--json", "save", "own edit"]), "save", 0, "saved");
    let saved = f.tip(REQUEST);
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 3, "refused");
    assert!(report.strings("files").contains(&"web/w.txt".to_string()));
    assert!(report.lines().contains("the request keeps its partners; its join takes only its own commits onto the zone"));
    assert_eq!(f.tip(REQUEST), saved);
    assert_eq!(fs::read(f.request.join("web/w.txt")).unwrap(), b"request edits partner line\n");
}

#[test]
fn adr47_release_zone_is_refused() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    let report = json::read(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 3);
    assert!(report.lines().contains("zone"));
}
