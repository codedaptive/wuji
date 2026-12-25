// codechi:test rit
//! SPEC-cli 05: folder widen/narrow joins Folders cone/record, Gitio sparse checkout and Snapshot's save boundary.
use super::fixture::GapFixture;
use crate::json;
use std::fs;
use wuji_api::GitRepo;

#[test]
fn harness_widen_then_narrow_restores_request_and_zone_cones_without_recording_a_need() {
    for kind in ["request", "zone"] {
        let s = GapFixture::new();
        s.cut(&[]);
        let path = if kind == "request" { &s.f.request } else { &s.zone };
        let name = path.to_str().unwrap();
        let record_path = s.f.git.git_dir(path).unwrap().join("wuji-folder.json");
        let record = fs::read(&record_path).unwrap();
        let needs_path = s.f.git.common_dir().unwrap().join("wuji/needs.jsonl");
        let needs = fs::read(&needs_path).ok();
        let cone = s.cone(path);
        assert!(!path.join("web/w.txt").exists(), "{kind}: the added path starts outside the cone");
        s.harness(&["folder", "widen", name, "web"], 0);
        assert_eq!(fs::read(path.join("web/w.txt")).unwrap(), b"web base\n", "{kind}");
        assert_ne!(s.cone(path), cone, "{kind}");
        crate::support::write(path, "web/w.txt", b"edit outside work-order paths\n");
        s.harness(&["folder", "narrow", name], 0);
        assert_eq!(s.cone(path), cone, "{kind}");
        assert_eq!(fs::read(path.join("web/w.txt")).unwrap(), b"edit outside work-order paths\n", "{kind}");
        assert_eq!(fs::read(&record_path).unwrap(), record, "{kind}: no needed path recorded");
        assert_eq!(fs::read(&needs_path).ok(), needs, "{kind}: no need line written");
        if kind == "request" {
            let old = s.f.tip(crate::support::REQUEST);
            let kept = s.f.command(path, &["--json", "save", "Outside keeps its base"]);
            let kept = json::check(kept, "save", 0, "unchanged");
            assert!(!kept.flag("written"));
            assert_eq!(s.f.tip(crate::support::REQUEST), old);
            assert_eq!(fs::read(path.join("web/w.txt")).unwrap(), b"edit outside work-order paths\n");
            crate::support::write(path, "web/new.txt", b"new outside the cone\n");
            let refused = json::read(s.f.command(path, &["--json", "save", "New outside must not save"]), "save", 3);
            assert!(refused.strings("lines").iter().any(|line| line.contains("web/new.txt")));
            assert_eq!(s.f.tip(crate::support::REQUEST), old);
        }
    }
}
