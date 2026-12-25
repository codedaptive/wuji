// codechi:test rit
use super::fixture::World;
use crate::json::check;
use crate::support::{raw, write};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{Oid, RecordedBase};
use std::fs;
use std::path::{Path, PathBuf};
use wuji_system::System;

const PARTNER_FILE: &str = "sub/peer.txt";
const PARTNER_BYTES: &[u8] = b"partner work, saved, never joined\n";

struct Cut {
    w: World,
    r: PathBuf,
    peer_tip: Oid,
    r_before: Oid,
    folder_before: (Vec<u8>, Vec<(PathBuf, Vec<u8>)>),
    record_before: Option<RecordedBase>,
}

fn recorded(w: &World, folder: &Path) -> Option<RecordedBase> {
    let git_dir = w.s.f.git.git_dir(folder).unwrap();
    folders::make::read_recorded_base(&System, &git_dir).unwrap()
}

fn partners_of(w: &World, folder: &Path) -> Vec<(String, Option<String>)> {
    recorded(w, folder).map(|base| base.partners.into_iter().map(|p| (p.zone, p.request)).collect()).unwrap_or_default()
}

fn holds(w: &World, tip: &Oid, path: &str) -> bool {
    !raw(&w.s.f.git, &["ls-tree", "--name-only", tip.as_str(), "--", path]).is_empty()
}

fn tip_of(w: &World, refname: &str) -> Oid {
    w.s.f.git.read_ref(refname).unwrap().unwrap()
}

fn cut_with_saved_partner_then_zone_move() -> Cut {
    let w = World::new();
    let peer = w.request("b", "peer");
    write(&peer, PARTNER_FILE, PARTNER_BYTES);
    check(w.s.f.command(&peer, &["--json", "save", "Partner work"]).output().unwrap(), "save", 0, "saved");
    let peer_tip = tip_of(&w, "refs/heads/req/b/peer");
    w.core(&[("src/file", b"published core contribution\n")]);
    let r = w.s.f.root.join("request-core-r");
    w.s.app(&["folder", "request", "core", "r", r.to_str().unwrap(), "--paths", "src", "sub", "--with", "b/peer"], 0, "made");
    write(&r, "src/r.txt", b"r's own work\n");
    check(w.s.f.command(&r, &["--json", "save", "R work"]).output().unwrap(), "save", 0, "saved");
    let r_before = tip_of(&w, "refs/heads/req/core/r");
    assert!(holds(&w, &r_before, PARTNER_FILE), "the cut put r on the partner merge");
    assert_eq!(partners_of(&w, &r), vec![("b".to_string(), Some("peer".to_string()))]);
    let core_before = w.tip("core");
    let (_, origin) = w.publish();
    let folder_before = w.folder_state(&r);
    let record_before = recorded(&w, &r);
    let report = w.after(0, "after-published");
    assert_ne!(w.tip("core"), core_before, "the zone moved");
    assert!(report.strings("rebase").contains(&"r".to_string()), "{:?}", report.strings("lines"));
    w.assert_origin(&origin);
    Cut { w, r, peer_tip, r_before, folder_before, record_before }
}

#[test]
fn after_publish_leaves_a_saved_request_on_its_partner_merge_and_join_keeps_it() {
    let Cut { w, r, peer_tip, r_before, folder_before, record_before } = cut_with_saved_partner_then_zone_move();
    assert_eq!(tip_of(&w, "refs/heads/req/core/r"), r_before, "after-publish moves no request branch");
    assert_eq!(w.folder_state(&r), folder_before, "after-publish");
    assert_eq!(recorded(&w, &r), record_before, "after-publish");
    assert_eq!(partners_of(&w, &r), vec![("b".to_string(), Some("peer".to_string()))], "after-publish");
    assert_eq!(fs::read(r.join(PARTNER_FILE)).unwrap(), PARTNER_BYTES, "after-publish");
    let joined = check(w.s.f.command(&r, &["--json", "join"]).output().unwrap(), "join", 0, "rebased");
    let after = tip_of(&w, "refs/heads/req/core/r");
    assert!(holds(&w, &after, PARTNER_FILE), "join dropped the partner: {}", joined.lines());
    assert_eq!(partners_of(&w, &r), vec![("b".to_string(), Some("peer".to_string()))], "join");
    assert_eq!(fs::read(r.join(PARTNER_FILE)).unwrap(), PARTNER_BYTES, "join");
    assert_eq!(tip_of(&w, "refs/heads/req/b/peer"), peer_tip);
}

#[test]
fn release_after_the_zone_move_drops_a_partner_that_never_joined_or_published() {
    let Cut { w, r, peer_tip, .. } = cut_with_saved_partner_then_zone_move();
    let released = w.s.app(&["folder", "release", r.to_str().unwrap()], 0, "released");
    let after = tip_of(&w, "refs/heads/req/core/r");
    assert!(!holds(&w, &after, PARTNER_FILE), "{}", released.lines());
    assert!(partners_of(&w, &r).is_empty());
    assert!(!r.join(PARTNER_FILE).exists());
    assert_eq!(tip_of(&w, "refs/heads/req/b/peer"), peer_tip, "the partner is still open");
    assert!(!holds(&w, &w.tip("b"), PARTNER_FILE), "zone b does not hold the partner's work");
    assert!(!holds(&w, &w.tip("core"), PARTNER_FILE), "zone core does not hold the partner's work");
}
