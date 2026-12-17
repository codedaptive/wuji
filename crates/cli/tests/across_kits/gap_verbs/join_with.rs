// codechi:test rit
//! SPEC-cli 03: run_join(--with) -> Join partner-side/remerge/replay -> Folders record/move and Snapshot save.
use super::fixture::GapFixture;
use crate::support::{write, REQUEST, ZONE};
use std::fs;

#[test]
fn join_with_an_open_request_keeps_own_work_and_joins_without_partner_content() {
    let s = GapFixture::new();
    s.cut(&["--with", "web"]);
    let partner = s.open_peer();
    write(&s.f.request, "src/core/c.txt", b"own work before remerge\n");
    s.agent(&s.f.request, &["save", "Own work"]);
    let joined = s.agent(&s.f.request, &["join", "--with", "web/peer"]);
    assert_eq!(joined.text("outcome"), "rebased");
    let tip = s.f.tip(REQUEST);
    assert_eq!(s.bytes(&tip, "web/w.txt"), b"open partner work\n");
    assert_eq!(s.bytes(&tip, "src/core/c.txt"), b"own work before remerge\n");
    assert_eq!(s.f.tip("refs/heads/req/web/peer"), partner);
    assert_eq!(s.f.tip(ZONE), s.f.base, "a remerge must stop before moving the zone");
    s.index_at(&s.f.request, &tip);
    assert_eq!(fs::read(s.f.request.join("src/core/c.txt")).unwrap(), b"own work before remerge\n");
    let record = folders::make::read_recorded_base(&s.f.git.git_dir(&s.f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.partners.len(), 1);
    assert_eq!(record.partners[0].tip, partner);
    let joined = s.agent(&s.f.request, &["join", "--with", "web/peer"]);
    assert_eq!(joined.text("outcome"), "joined");
    let zone = s.f.tip(ZONE);
    assert_eq!(s.bytes(&zone, "src/core/c.txt"), b"own work before remerge\n");
    assert_eq!(s.bytes(&zone, "web/w.txt"), b"web base\n", "only the request's own work reaches its zone");
    let status = s.agent(&s.f.request, &["status"]);
    assert!(status.strings("partners").is_empty());
    s.index_at(&s.f.request, &s.f.tip(REQUEST));
}
