// codechi:test rit
use std::fs;
use super::set_aside_support::{git, Fixture};
use crate::json;
use wuji_api::GitRefs;

#[test]
fn receipts_joined_after_zone_rewrite() {
    let f = Fixture::new(true);
    fs::write(f.request.join("src/file"), "request work\n").unwrap();
    fs::write(f.request.join("check.receipt"), "request receipt\n").unwrap();
    let saved = f.run(&f.request, &["save", "Request work"]);
    assert!(saved.status.success(), "{saved:?}");
    let joined = f.run(&f.request, &["join"]);
    assert!(joined.status.success(), "{joined:?}");
    fs::write(f.repo.path.join("src/file"), "request work\n").unwrap();
    fs::write(f.repo.path.join("check.receipt"), "zone receipt\n").unwrap();
    git(&f.repo.path, &["add", "src/file", "check.receipt"]);
    git(&f.repo.path, &["commit", "-qm", "rewritten zone"]);
    let tip = f.git.rev_parse("HEAD").unwrap().unwrap();
    git(&f.repo.path, &["update-ref", "refs/heads/zone/core", tip.as_str()]);
    let request = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    assert_ne!(request, tip);
    let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap()]);
    json::check(out, "folder", 0, "removed");
    assert!(!f.request.exists());
}
