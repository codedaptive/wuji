// codechi:test rit
//! SPEC-cli 06/ADR 0048: run_after_publish without a published zone -> Land after_hotfix_settling -> Join replay/Oplog
//! zone moves -> Folders/Gitio folder catch-up. The published origin is real Git fixture setup, not another verb's test.
use crate::{after_publish::fixture::World, json, support::raw};
use wuji_api::{GitObjects, GitRefs, GitRepo};

#[test]
fn after_publish_without_a_published_zone_replays_every_named_zone_and_moves_only_their_zone_folders() {
    let w = World::new();
    let core = w.core(&[("src/file", b"core's own contribution\n")]);
    let request_b = w.request("b", "local");
    let b = w.join(&request_b, "b", "local", &[("src/b-only", b"b's own contribution\n")]);
    let core_folder = w.folder_state(&w.s.f.request);
    let b_folder = w.folder_state(&request_b);
    let origin = w.s.f.commit(&w.s.f.base, &[("src/hotfix", b"published hotfix\n")], "hotfix\n");
    raw(&w.s.f.git, &["push", "-q", "origin", &format!("{origin}:refs/heads/main")]);
    for reference in ["refs/heads/main", "refs/heads/integration"] {
        raw(&w.s.f.git, &["update-ref", reference, origin.as_str()]);
    }
    let remote = w.s.remote_refs();
    let r = json::read(w.s.command(w.s.f.git.repo(),
        &["after-publish", "--move", "core", "--move", "b"]).output().unwrap(), "after-publish", 0);
    assert_eq!(r.strings("moved"), &["core", "b"]);
    assert!(r.strings("conflicted").is_empty());
    assert_eq!(r.strings("folders_moved"), &[w.s.f.zone.display().to_string(), w.b.display().to_string()]);
    for (name, old, folder, path, bytes) in [
        ("core", &core, &w.s.f.zone, "src/file", b"core's own contribution\n".as_slice()),
        ("b", &b, &w.b, "src/b-only", b"b's own contribution\n".as_slice()),
    ] {
        let tip = w.tip(name);
        assert_ne!(&tip, old);
        assert_eq!(w.s.f.git.commit_info(&tip).unwrap().parents, vec![origin.clone()]);
        w.folder_at(folder, &tip, &[(path, bytes), ("src/hotfix", b"published hotfix\n")]);
    }
    assert_eq!(w.s.f.head(), core);
    assert_eq!(w.s.f.git.read_ref("refs/heads/req/b/local").unwrap(), Some(b));
    assert_eq!(w.folder_state(&w.s.f.request), core_folder);
    assert_eq!(w.folder_state(&request_b), b_folder);
    assert_eq!(w.s.remote_refs(), remote);
    w.assert_origin(&origin);
    assert!(!w.s.f.common.join("wuji/landing.json").exists());
}
