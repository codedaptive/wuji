// codechi:test rit
//! SPEC-cli 05/06: refresh --with joins Join merge, Folders merge record/cone, Gitio move and commit-files refusal.
use super::fixture::GapFixture;
use crate::support::{raw, ZONE};
use gitio::Git;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::Oid;
use std::fs;

#[test]
fn zone_refresh_uses_partner_tree_without_moving_its_branch_and_plain_refresh_returns_it() {
    let s = GapFixture::new();
    let path = s.zone.to_str().unwrap();
    let record_path = s.f.git.git_dir(&s.zone).unwrap().join("wuji-folder.json");
    let record = fs::read(&record_path).unwrap();
    let cone = s.cone(&s.zone);
    let r = s.harness(&["folder", "refresh", path, "--with", "web"], 0);
    let merge = Oid::parse(r.text("merge")).unwrap();
    assert_eq!(s.f.git.commit_info(&merge).unwrap().parents, vec![s.f.base.clone(), s.f.web.clone()]);
    assert_eq!(s.f.tip(ZONE), s.f.base);
    assert_eq!(raw(&Git::new(&s.zone), &["symbolic-ref", "HEAD"]), b"refs/heads/zone/core\n");
    s.index_at(&s.zone, &merge);
    assert_eq!(fs::read(s.zone.join("web/w.txt")).unwrap(), b"web partner\n");
    assert_ne!(fs::read(&record_path).unwrap(), record, "the merge must be durable before the folder moves");
    assert_ne!(s.cone(&s.zone), cone);
    let before = (s.f.tip(ZONE), s.f.git.index_tree(&s.zone).unwrap(), fs::read(&record_path).unwrap());
    let refused = crate::json::read(s.f.command(&s.zone,
        &["--json", "--actor", "gap-rit", "commit-files", "web/w.txt"]), "commit-files", 3);
    assert!(refused.text("next").contains("folder refresh"));
    assert_eq!((s.f.tip(ZONE), s.f.git.index_tree(&s.zone).unwrap(), fs::read(&record_path).unwrap()), before);
    s.harness(&["folder", "refresh", path], 0);
    s.index_at(&s.zone, &s.f.base);
    assert_eq!(s.f.tip(ZONE), s.f.base);
    assert_eq!(fs::read(&record_path).unwrap(), record);
    assert_eq!(s.cone(&s.zone), cone);
    assert!(!s.zone.join("web/w.txt").exists());
}
