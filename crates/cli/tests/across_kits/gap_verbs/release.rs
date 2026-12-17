// codechi:test rit
//! SPEC-cli 05: folder release joins Snapshot save, Join release_partners, Oplog base values and Folders move.
use super::fixture::GapFixture;
use crate::support::{write, REQUEST, ZONE};
use std::fs;

#[test]
fn release_saves_own_edit_and_removes_partner_content_before_the_plain_join() {
    let s = GapFixture::new();
    s.cut(&["--with", "web"]);
    write(&s.f.request, "src/core/c.txt", b"saved before release\n");
    s.agent(&s.f.request, &["save", "First own commit"]);
    write(&s.f.request, "src/core/new.txt", b"unsaved at release\n");
    let peer_before = s.f.tip("refs/heads/zone/web");
    let released = s.harness(&["folder", "release", s.f.request.to_str().unwrap()], 0);
    assert_eq!(released.text("outcome"), "released");
    let tip = s.f.tip(REQUEST);
    assert_eq!(s.f.tip(ZONE), s.f.base);
    assert_eq!(s.f.tip("refs/heads/zone/web"), peer_before);
    for (path, bytes) in [("src/core/c.txt", b"saved before release\n".as_slice()),
        ("src/core/new.txt", b"unsaved at release\n".as_slice())] {
        assert_eq!(s.bytes(&tip, path), bytes);
        assert_eq!(fs::read(s.f.request.join(path)).unwrap(), bytes);
    }
    assert_eq!(s.bytes(&tip, "web/w.txt"), b"web base\n");
    s.index_at(&s.f.request, &tip);
    let record = folders::make::read_recorded_base(&s.f.git.git_dir(&s.f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.base, s.f.base);
    assert!(record.partners.is_empty(), "a plain record remains; only its partners key is removed");
    let status = s.agent(&s.f.request, &["status"]);
    assert!(status.strings("partners").is_empty());
    assert!(status.flag("saved"));
    let repeat = s.harness(&["folder", "release", s.f.request.to_str().unwrap()], 0);
    assert_eq!(repeat.text("outcome"), "not-on-partners");
    assert_eq!(s.f.tip(REQUEST), tip);
    let joined = s.agent(&s.f.request, &["join"]);
    assert_eq!(joined.text("outcome"), "joined");
    let zone = s.f.tip(ZONE);
    assert_eq!(s.bytes(&zone, "src/core/new.txt"), b"unsaved at release\n");
    assert_eq!(s.bytes(&zone, "web/w.txt"), b"web base\n");
}
