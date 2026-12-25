// codechi:test rit
use std::fs;
use crate::{json, support::{fixture_partners::Partners, raw, write, REQUEST}};
use wuji_api::GitRefs;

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
fn release_refuses_an_orphan_attempt_folder() {
    let f = Partners::new();
    f.set();
    let tries = f.repo.path.join("tries");
    json::check(f.command(&f.request, &["--json", "--actor", "harness", "folder", "attempts", "1", tries.to_str().unwrap()]), "folder", 0, "made");
    let branch = "refs/heads/try/core/task/1";
    assert!(tries.join("try-1").is_dir());
    assert!(f.git.read_ref(branch).unwrap().is_some());
    raw(&f.git, &["update-ref", "-d", branch]);
    assert!(f.git.read_ref(branch).unwrap().is_none());
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", f.request.to_str().unwrap()]), "folder", 3, "refused");
    assert!(report.lines().contains("try-1"));
    assert_eq!(report.text("next"),
        "ccwuji folder keep <k> --actor <name> or ccwuji folder drop --actor <name>, run in the request's folder");
}

#[test]
fn adr47_release_zone_is_refused() {
    let f = Partners::new();
    let zone = f.repo.path.join("zone-folder");
    let path = zone.to_str().unwrap();
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "zone", "core", path]), "folder", 0, "made");
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "release", path]), "folder", 3, "refused");
    assert_eq!(report.strings("lines"), &[
        format!("{} is the zone folder of zone core: ccwuji folder release takes a request folder", zone.display()),
        "nothing changed".to_string(),
    ]);
}
