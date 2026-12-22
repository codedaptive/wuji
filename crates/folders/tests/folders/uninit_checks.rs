// codechi:test rit
//! Uninit's read-only check of gone and unreachable folders.
#[cfg(unix)]
use super::every_support::Every;
#[cfg(unix)]
use super::maintenance_support::{edit_volume, SNAP};
#[cfg(unix)]
use crate::support::run;
#[cfg(unix)]
use folders::FolderLeft;
#[cfg(unix)]
use std::fs;

#[cfg(unix)]
#[test]
fn uninit_checks_report_only_unreachable_or_gone_snapshots_with_work() {
    use std::os::unix::fs::MetadataExt;
    for case in ["request-different", "request-branch-gone", "attempt-different", "unreachable", "same-tree", "orphan", "no-snapshot"] {
        let e = Every::new(2);
        let (path, snapshot_ref, snapshot) = match case {
            "request-different" => {
                let tree = String::from_utf8(run(&e.a.f.git, &["rev-parse", "HEAD:kit"])).unwrap();
                let commit = super::attempt_support::oid(run(&e.a.f.git, &["commit-tree", tree.trim(), "-p", e.a.f.head.as_str(), "-m", "snapshot work"]));
                run(&e.a.f.git, &["update-ref", SNAP, commit.as_str()]);
                (e.a.request.clone(), SNAP.to_string(), Some(commit))
            }
            "request-branch-gone" => {
                run(&e.a.f.git, &["update-ref", SNAP, e.a.f.head.as_str()]);
                run(&e.a.f.git, &["update-ref", "-d", "refs/heads/req/red/one"]);
                (e.a.request.clone(), SNAP.to_string(), Some(e.a.f.head.clone()))
            }
            "attempt-different" | "orphan" => {
                let commit = e.a.trysnap(1, true);
                if case == "orphan" { e.a.orphan(1); }
                (e.a.folder(1), "refs/wuji/trysnap/red/one/1".into(), Some(commit))
            }
            "same-tree" => {
                let commit = e.a.trysnap(1, false);
                (e.a.folder(1), "refs/wuji/trysnap/red/one/1".into(), Some(commit))
            }
            "unreachable" => {
                let volume = fs::metadata(&e.a.request).unwrap().dev();
                edit_volume(&e.a.f.git.git_dir(&e.a.request).unwrap().join("wuji-folder.json"), volume, Some(volume.checked_add(1).unwrap()));
                (e.a.request.clone(), String::new(), None)
            }
            "no-snapshot" => (e.a.request.clone(), String::new(), None),
            _ => unreachable!(),
        };
        fs::remove_dir_all(&path).unwrap();
        let before = e.a.state();
        let found = folders::uninit_folder_checks(&e.a.f.git).unwrap();
        match case {
            "request-different" | "request-branch-gone" | "attempt-different" | "orphan" => assert_eq!(found, vec![FolderLeft::GoneSnapshot {
                path, snapshot_ref, snapshot: snapshot.unwrap(),
            }], "{case}"),
            "unreachable" => assert!(matches!(&found[..], [FolderLeft::Unreachable { path: actual, why }] if *actual == path && !why.is_empty()), "{case}: {found:?}"),
            _ => assert!(found.is_empty(), "{case}: {found:?}"),
        }
        assert_eq!(e.a.state(), before, "{case}");
    }
}
