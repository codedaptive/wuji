// codechi:test zit
use super::attempt_support::trysnap_ref;
use super::every_support::Every;
use super::maintenance_support::{checkout_on, edit_volume, refs, BRANCH, SNAP};
use crate::support::{commit_paths, set_ref, Fixture};
use wuji_types::{FolderError, FolderLeft, Oid};
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};

#[test]
fn uninit_checks_report_only_unreachable_or_gone_snapshots_with_work() {
    for case in ["request-different", "request-branch-gone", "attempt-different", "unreachable", "same-tree", "orphan", "no-snapshot", "gone-zone"] {
        let e = Every::new(2);
        let f = &e.a.f;
        let (path, snapshot_ref, snapshot) = match case {
            "request-different" => {
                let commit = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"snapshot work\n"))], "snapshot work");
                set_ref(f.git, SNAP, None, &commit);
                (e.a.request.clone(), SNAP.to_string(), Some(commit))
            }
            "request-branch-gone" => {
                set_ref(f.git, SNAP, None, &f.head);
                let tip = f.git.read_ref(BRANCH).unwrap().unwrap();
                set_ref(f.git, BRANCH, Some(&tip), &Oid::parse(&"0".repeat(40)).unwrap());
                (e.a.request.clone(), SNAP.to_string(), Some(f.head.clone()))
            }
            "attempt-different" | "orphan" => {
                let commit = e.a.trysnap(1, true);
                if case == "orphan" { e.a.orphan(1); }
                (e.a.folder(1), trysnap_ref(1), Some(commit))
            }
            "same-tree" => {
                let commit = e.a.trysnap(1, false);
                (e.a.folder(1), trysnap_ref(1), Some(commit))
            }
            "unreachable" => {
                let volume = f.files.volume_of(&e.a.request).unwrap();
                let record = f.git.git_dir(&e.a.request).unwrap().join("wuji-folder.json");
                edit_volume(f, &record, volume, Some(volume.checked_add(1).unwrap()));
                (e.a.request.clone(), String::new(), None)
            }
            "no-snapshot" => (e.a.request.clone(), String::new(), None),
            "gone-zone" => (e.zone.clone(), String::new(), None),
            _ => unreachable!(),
        };
        f.files.remove_tree(&path).unwrap();
        let before = e.a.state();
        let found = folders::uninit_folder_checks(f.git, &*f.files).unwrap();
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

#[test]
fn uninit_checks_report_a_gone_checkout_only_when_its_snapshot_holds_work() {
    for case in ["same-tree snap", "no snap", "differing snap", "branch gone", "parent holds the snap", "head on another branch"] {
        let f = Fixture::new();
        checkout_on(&f, "refs/heads/fix-a");
        let path = f.top.join("checkout");
        let (expected, snapshot) = match case {
            "differing snap" => {
                let work = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"checkout work\n"))], "checkout work");
                set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &work);
                (vec![FolderLeft::GoneSnapshot {
                    path: path.clone(),
                    snapshot_ref: "refs/wuji/checkout-snap/fix-a".to_string(),
                    snapshot: work.clone(),
                }], Some(work))
            }
            "parent holds the snap" => {
                let work = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"checkout work\n"))], "checkout work");
                set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &work);
                set_ref(f.git, "refs/heads/topic", Some(&f.head), &work);
                (vec![FolderLeft::GoneSnapshot {
                    path: path.clone(),
                    snapshot_ref: "refs/wuji/checkout-snap/fix-a".to_string(),
                    snapshot: work.clone(),
                }], Some(work))
            }
            "head on another branch" => {
                let work = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"checkout work\n"))], "checkout work");
                set_ref(f.git, "refs/heads/other", None, &work);
                f.git.put_on_branch(&path, "refs/heads/other", None).unwrap();
                assert_eq!(f.git.head(&path).unwrap(), (Some("refs/heads/other".into()), Some(work)));
                assert_eq!(f.git.read_ref("refs/heads/fix-a").unwrap(), Some(f.head.clone()));
                set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &f.head);
                (vec![], Some(f.head.clone()))
            }
            "branch gone" => {
                set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &f.head);
                set_ref(f.git, "refs/heads/fix-a", Some(&f.head), &Oid::parse(&"0".repeat(40)).unwrap());
                (vec![FolderLeft::GoneSnapshot {
                    path: path.clone(),
                    snapshot_ref: "refs/wuji/checkout-snap/fix-a".to_string(),
                    snapshot: f.head.clone(),
                }], Some(f.head.clone()))
            }
            "same-tree snap" => {
                set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &f.head);
                (vec![], Some(f.head.clone()))
            }
            "no snap" => (vec![], None),
            _ => unreachable!(),
        };
        f.files.remove_tree(&path).unwrap();
        let before = refs(f.git);
        let found = folders::uninit_folder_checks(f.git, &*f.files).unwrap();
        assert_eq!(refs(f.git), before, "{case}");
        assert_eq!(f.git.read_ref("refs/wuji/checkout-snap/fix-a").unwrap(), snapshot, "{case}");
        assert_eq!(found, expected, "{case}");
    }
}

#[test]
fn uninit_checks_refuse_a_malformed_record() {
    let e = Every::new(2);
    let f = &e.a.f;
    let record = folders::record::record_path(&f.git.git_dir(&e.a.request).unwrap());
    f.files.write_whole(&record, b"not json").unwrap();
    let error = folders::uninit_folder_checks(f.git, &*f.files).unwrap_err();
    assert!(matches!(&error, FolderError::Record { path, .. } if *path == record), "{error:?}");
}

#[test]
fn uninit_checks_report_every_finding() {
    let e = Every::new(2);
    let expected = [1, 2].map(|k| FolderLeft::GoneSnapshot {
        path: e.a.folder(k), snapshot_ref: trysnap_ref(k), snapshot: e.a.trysnap(k, true),
    });
    for k in [2, 1] { e.a.f.files.remove_tree(&e.a.folder(k)).unwrap(); }
    let found = folders::uninit_folder_checks(e.a.f.git, &*e.a.f.files).unwrap();
    assert_eq!(found.len(), expected.len());
    for item in &expected { assert!(found.contains(item), "missing {item:?}: {found:?}"); }
}
