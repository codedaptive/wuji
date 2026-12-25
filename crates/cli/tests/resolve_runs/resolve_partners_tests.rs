// codechi:test zit
use crate::{json, support::{fixture_partners::{partners, text, Partners}, raw, REQUEST}};
use std::fs;
use wuji_api::GitObjects;

#[test]
fn resolve_partners_kept_on_clean_rebuild() {
    let f = Partners::new();
    let web = f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    f.set();
    fs::write(f.request.join("Cargo.toml"), b"request\n").unwrap();
    fs::write(f.request.join("src/core/c.txt"), b"own work\n").unwrap();
    raw(&f.local(), &["add", "--sparse", "Cargo.toml", "src/core/c.txt"]);
    raw(&f.local(), &["commit", "-qm", "request"]);

    json::check(f.app("join"), "join", 1, "conflicted");
    assert_eq!(f.app("resolve").status.code(), Some(1));
    fs::write(f.request.join("Cargo.toml"), b"[workspace]\n").unwrap();
    let out = f.app("resolve");
    let body = text(&out);
    let report = json::check(out, "resolve", 0, "rebased");
    assert_eq!(report.text("next"), "ccwuji join");
    assert!(body.contains(&partners(&web)), "{body}");
    assert!(!body.contains("\"left_partners\""), "{body}");

    let parents = f.git.commit_info(&f.tip(REQUEST)).unwrap().parents;
    assert_eq!(parents.len(), 1);
    let merge = &parents[0];
    assert_eq!(f.git.commit_info(merge).unwrap().parents, vec![f.zone(), web.clone()]);
    assert!(body.contains(&format!("replayed onto a new merge {merge} of the zone with its partners")), "{body}");
    assert!(!body.contains("replayed onto the zone;"), "{body}");
    let out = f.app("status");
    let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str());
    assert!(body.contains(&partners(&web)), "{body}");
    assert_eq!(fs::read(f.request.join("Cargo.toml")).unwrap(), b"web\n");
    assert_eq!(fs::read(f.request.join("src/core/c.txt")).unwrap(), b"own work\n");
}
