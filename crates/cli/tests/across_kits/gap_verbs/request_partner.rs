// codechi:test rit
//! SPEC-cli 05 cut --with a request joins run_folder_request, Join side selection and Folders recorded base.
use super::fixture::GapFixture;
use crate::support::REQUEST;

#[test]
fn request_cut_reads_the_saved_partner_branch_not_its_zone_or_snapshot() {
    let s = GapFixture::new();
    let partner = s.open_peer();
    crate::support::write(&s.peer, "web/w.txt", b"unsaved partner edit\n");
    crate::json::read(s.f.command(&s.peer, &["--json", "--actor", "gap-rit", "snapshot"]), "snapshot", 0);
    s.cut(&["--with", "web/peer"]);
    let tip = s.f.tip(REQUEST);
    assert_eq!(s.bytes(&tip, "web/w.txt"), b"open partner work\n");
    assert_eq!(s.bytes(&tip, "src/core/c.txt"), b"core base\n");
    let record = folders::make::read_recorded_base(&s.f.git.git_dir(&s.f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.partners.len(), 1);
    assert_eq!(record.partners[0].zone, "web");
    assert_eq!(record.partners[0].tip, partner);
    assert_eq!(s.f.git.commit_info(&tip).unwrap().parents, vec![s.f.base.clone(), partner]);
    s.index_at(&s.f.request, &tip);
    assert_eq!(std::fs::read(s.peer.join("web/w.txt")).unwrap(), b"unsaved partner edit\n");
}
