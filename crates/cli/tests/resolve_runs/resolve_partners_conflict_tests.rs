// codechi:test zit
use crate::{json, support::{fixture_partners::{text, Partners}, REQUEST}};
use std::fs;
use wuji_api::GitObjects;

#[test]
fn resolve_partners_left_on_conflicting_rebuild_then_join_pauses() {
    let f = Partners::new();
    f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    f.set();
    f.commit_request("Cargo.toml", b"request\n");

    json::check(f.app("join"), "join", 1, "conflicted");
    assert_eq!(f.app("resolve").status.code(), Some(1));
    fs::write(f.request.join("Cargo.toml"), b"request\n").unwrap();
    let out = f.app("resolve");
    let body = text(&out);
    let report = json::check(out, "resolve", 0, "rebased");
    assert_eq!(report.text("next"), "ccwuji join");
    assert!(body.contains("\"left_partners\":[{\"zone\":\"web\",\"files\":[\"Cargo.toml\"]}]"), "{body}");
    assert!(!body.contains("\"partners\":[{"), "{body}");

    let zone = f.zone();
    assert_eq!(f.git.commit_info(&f.tip(REQUEST)).unwrap().parents, vec![zone.clone()]);
    let out = f.app("status");
    let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), zone.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");

    let report = json::check(f.command(&f.request, &["--json", "join", "--with", "web"]), "join", 1, "conflicted");
    assert_eq!(report.text("next"), "ccwuji resolve");
}
