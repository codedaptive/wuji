// codechi:test rit
//! CLI run_sweep -> real Folders ref choice/deletion and build sweep -> Oplog/Gitio, including the sweep policy.
use super::fixture::*;
use crate::support::{raw, write};
use wuji_api::{GitFolder, GitRepo};
use wuji_types::{OpPhase, OpResult};
use std::{fs, path::{Path, PathBuf}};

#[test]
fn sweep_deletes_extra_closed_snapshot_and_removed_zone_replay_refs_in_one_actor_op_but_keeps_live_zones() {
    let w = World::new(); let extra = "refs/t3/checkpoint";
    let closed = "refs/wuji/snap/core/closed"; let gone = "refs/wuji/replayed/gone/source";
    let core = "refs/wuji/replayed/core/source"; let b = "refs/wuji/replayed/b/source";
    for name in [extra, closed, gone, core, b] { raw(&w.s.f.git, &["update-ref", name, w.s.f.base.as_str()]); }
    let start = w.s.f.records().len(); let remote = w.s.remote_refs();
    let files = (w.folder_state(&w.s.f.request), w.folder_state(&w.s.f.zone), w.folder_state(&w.b));
    let r = app(&w, &["sweep", "--ref", extra, "--key", "holder-only-sweep"], 0, "swept");
    assert_eq!(r.strings("deleted"), &[closed, gone, extra]); assert!(r.strings("removed").is_empty()); assert!(r.is_null("freed_bytes"));
    assert_eq!(r.strings("lines"), &[format!("deleted {closed}"), format!("deleted {gone}"), format!("deleted {extra}"), "build dirs not swept: no --idle-days".into()]);
    for name in [closed, gone, extra] { assert_eq!(ref_at(&w, name), None); }
    for name in [core, b] { assert_eq!(ref_at(&w, name), Some(w.s.f.base.clone())); }
    let records = w.s.f.records(); let added = &records[start..]; assert_eq!(added.len(), 2);
    assert_eq!(added.iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Intent, OpPhase::Done]);
    let done = &added[1]; assert_eq!(done.kind, "folder-sweep-refs"); assert_eq!(done.actor, "snapshot-overlap-disk-sweep");
    assert_eq!(done.reason, "sweep 3 refs"); assert_eq!(done.result, Some(OpResult::Moved));
    assert_eq!(done.key, format!("folders:sweep-refs:{}", done.op_id)); assert_ne!(done.key, "holder-only-sweep");
    assert_eq!(done.moves.iter().map(|m| m.refname.as_str()).collect::<Vec<_>>(), vec![closed, gone, extra]);
    assert!(done.moves.iter().all(|m| m.old == Some(w.s.f.base.clone()) && m.new.as_str() == "0000000000000000000000000000000000000000"));
    assert_eq!((w.folder_state(&w.s.f.request), w.folder_state(&w.s.f.zone), w.folder_state(&w.b)), files);
    assert_eq!(w.s.remote_refs(), remote); assert!(!oplog::lock_path_in(oplog_files::Files::at(&w.s.f.common).store(), &wuji_types::LockName::Folders).unwrap().exists());
    let mut config = w.s.f.init_args.clone(); config.zones.remove("b"); w.s.f.configure(&config);
    let r = app(&w, &["sweep"], 0, "swept"); assert_eq!(r.strings("deleted"), &[b]);
    assert_eq!(ref_at(&w, core), Some(w.s.f.base.clone())); assert_eq!(ref_at(&w, b), None);
    let before = observe(&w); let r = app(&w, &["sweep"], 0, "nothing-to-sweep");
    assert!(r.strings("deleted").is_empty()); assert_eq!(observe(&w), before);
}

#[test]
fn build_output_is_untouched_without_idle_days_then_zero_clears_only_wuji_build_dirs() {
    let w = World::new();
    write(&w.s.f.request, "target/deep/out", b"1234567890123"); write(&w.s.f.zone, "target/out", b"1234567");
    write(w.s.f.git.repo(), "target/main", b"main build stays");
    let before = observe(&w); let r = app(&w, &["sweep"], 0, "nothing-to-sweep");
    assert_eq!(r.strings("lines"), &["nothing to sweep", "build dirs not swept: no --idle-days"]);
    assert!(r.is_null("freed_bytes")); assert_eq!(observe(&w), before);
    let old_refs = refs(&w); let old_log = w.s.f.log(); let remote = w.s.remote_refs();
    let r = app(&w, &["sweep", "--idle-days", "0"], 0, "swept");
    let mut removed = r.strings("removed").to_vec(); removed.sort();
    let mut expected = vec![w.s.f.request.join("target").display().to_string(), w.s.f.zone.join("target").display().to_string()]; expected.sort();
    assert_eq!(removed, expected); assert_eq!(r.number("freed_bytes"), 20); assert!(r.strings("deleted").is_empty());
    assert!(!w.s.f.request.join("target").exists()); assert!(!w.s.f.zone.join("target").exists());
    assert_eq!(fs::read(w.s.f.git.repo().join("target/main")).unwrap(), b"main build stays");
    for folder in [&w.s.f.request, &w.s.f.zone, &w.b] {
        assert_eq!(fs::read(folder.join("src/file")).unwrap(), b"base\n");
        assert_eq!(fs::read(folder.join("sub/keep")).unwrap(), b"keep\n");
        assert_eq!(fs::read(folder.join("root.txt")).unwrap(), b"root\n");
    }
    assert_eq!(refs(&w), old_refs); assert_eq!(w.s.f.log(), old_log); assert_eq!(w.s.remote_refs(), remote);
    let before = observe(&w); let r = app(&w, &["sweep", "--idle-days", "0"], 0, "nothing-to-sweep");
    assert_eq!(r.number("freed_bytes"), 0); assert!(r.strings("removed").is_empty()); assert_eq!(observe(&w), before);
}

#[test]
fn refused_extra_ref_deletes_neither_valid_candidates_nor_build_output() {
    let w = World::new();
    for name in ["refs/t3/eligible", "refs/wuji/snap/core/closed"] { raw(&w.s.f.git, &["update-ref", name, w.s.f.base.as_str()]); }
    write(&w.s.f.request, "target/out", b"must remain"); let before = observe(&w);
    let r = app(&w, &["sweep", "--ref", "refs/t3/eligible", "--ref", "refs/heads/main", "--idle-days", "0"], 3, "refused");
    assert_eq!(r.strings("lines"), &["extra ref refs/heads/main is under refs/heads/"]);
    assert_eq!(r.text("next"), "ccwuji sweep with the same words without --ref refs/heads/main, with --actor <name>");
    assert_eq!(observe(&w), before); assert!(!oplog::lock_path_in(oplog_files::Files::at(&w.s.f.common).store(), &wuji_types::LockName::Folders).unwrap().exists());
}

/// Real binary run_sweep -> Folders folder_presence/sweep_refs/teardown -> Oplog's one ref transaction.
/// Each row owns its repositories; expected refs and paths come from this setup, not sweep's answer.
#[test]
fn sweep_tears_down_gone_joined_requests_and_preserves_unreachable_requests() {
    use crate::json::Value;

    let cases = [
        ("gone", true, false),
        #[cfg(unix)]
        ("unreachable", false, true),
        #[cfg(unix)]
        ("gone and unreachable", true, true),
    ];
    for (case, has_gone, has_unreachable) in cases {
        let w = World::new();
        let gone = has_gone.then(|| sweep_request(&w, "gone", &w.s.f.root));
        let parent = w.s.f.root.join("unreachable-parent");
        let blocked = has_unreachable.then(|| {
            fs::create_dir(&parent).unwrap();
            sweep_request(&w, "unreachable", &parent)
        });
        let blocked_before = blocked.as_ref().map(|folder| (
            fs::read(folders::record::record_path(&folder.admin)).unwrap(), w.folder_state(&folder.path),
        ));
        let remote = w.s.remote_refs();
        let before_refs = refs(&w);
        let before_log = w.s.f.log();
        let start = w.s.f.records().len();
        if let Some(folder) = &gone {
            // This test owns the disposable folder: simulate hand deletion, leaving Git's locked entry intact.
            fs::remove_dir_all(&folder.path).unwrap();
            assert!(!folder.path.exists());
            assert!(folder.admin.join("locked").is_file());
        }
        #[cfg(unix)]
        let denied = blocked.as_ref().map(|folder| {
            let guard = DeniedAccess::new(&parent);
            assert_eq!(fs::symlink_metadata(&folder.path).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
            guard
        });
        let report = app(&w, &["sweep"], 0, if has_gone { "swept" } else { "nothing-to-sweep" });
        #[cfg(unix)]
        drop(denied);
        let expected_gone: Vec<String> = gone.iter().map(|folder| folder.listed.display().to_string()).collect();
        assert_eq!(report.strings("gone"), expected_gone, "{case}");
        let mut deleted: Vec<String> = gone.iter().flat_map(|folder| [folder.branch.clone(), folder.snapshot.clone()]).collect();
        deleted.sort();
        let mut actual_deleted = report.strings("deleted").to_vec(); actual_deleted.sort();
        assert_eq!(actual_deleted, deleted, "{case}");
        assert!(report.strings("removed").is_empty(), "{case}");
        assert!(report.is_null("freed_bytes"), "{case}");
        let mut expected_lines: Vec<String> = deleted.iter().map(|name| format!("deleted {name}")).collect();
        expected_lines.extend(expected_gone.iter().map(|path| format!("tore down gone folder {path}")));
        if let Some(folder) = &blocked {
            let [Value::Object(fields)] = report.items("unreachable") else { panic!("{case}: one unreachable object required") };
            let [(path_key, Value::Text(path)), (why_key, Value::Text(why))] = fields.as_slice() else {
                panic!("{case}: unreachable must contain only path and why")
            };
            assert_eq!((path_key.as_str(), path.as_str()), ("path", folder.listed.to_str().unwrap()), "{case}");
            assert_eq!(why_key, "why"); assert!(!why.is_empty(), "{case}: missing refusal reason");
            expected_lines.push(format!("left unreachable folder {}: {why}", folder.listed.display()));
            assert_eq!(report.text("next"), "reach the volume each was on, then sweep again", "{case}");
            assert_eq!(ref_at(&w, &folder.branch), Some(w.s.f.base.clone()), "{case}");
            assert_eq!(ref_at(&w, &folder.snapshot), Some(w.s.f.base.clone()), "{case}");
            let after = (fs::read(folders::record::record_path(&folder.admin)).unwrap(), w.folder_state(&folder.path));
            assert_eq!(Some(after), blocked_before, "{case}: unreachable record/index/files changed");
            let listed = w.s.f.git.worktree_list().unwrap();
            let entry = listed.iter().find(|entry| entry.path == folder.listed).expect("unreachable entry must stay");
            assert_eq!(entry.admin_dir.as_ref(), Some(&folder.admin));
            assert_eq!(entry.branch.as_deref(), Some(folder.branch.as_str()));
        } else {
            assert!(report.strings("unreachable").is_empty());
            assert_eq!(report.text("next"), "nothing to do");
        }
        if !has_gone { expected_lines.push("nothing to sweep".into()); }
        expected_lines.push("build dirs not swept: no --idle-days".into());
        let mut actual_lines = report.strings("lines").to_vec(); actual_lines.sort(); expected_lines.sort();
        assert_eq!(actual_lines, expected_lines, "{case}");
        let records = w.s.f.records(); let added = &records[start..];
        if let Some(folder) = &gone {
            assert!(!folder.admin.exists(), "{case}: worktree administration left behind");
            assert!(!w.s.f.git.worktree_list().unwrap().iter().any(|entry| entry.path == folder.listed));
            for name in [&folder.branch, &folder.snapshot] { assert_eq!(ref_at(&w, name), None, "{case}"); }
            assert_eq!(added.len(), 2, "{case}: one sweep op must remove both refs");
            assert_eq!(added.iter().map(|record| record.phase).collect::<Vec<_>>(), [OpPhase::Intent, OpPhase::Done]);
            assert_eq!(added[0].op_id, added[1].op_id);
            assert_eq!(added[0].moves, added[1].moves);
            for record in added {
                assert_eq!(record.kind, "folder-sweep-refs");
                assert_eq!(record.actor, "snapshot-overlap-disk-sweep");
                let mut names: Vec<_> = record.moves.iter().map(|m| m.refname.clone()).collect(); names.sort();
                assert_eq!(names, deleted, "{case}: an unreachable folder must have no move");
                assert!(record.moves.iter().all(|m| m.old == Some(w.s.f.base.clone()) && m.new.as_str() == "0000000000000000000000000000000000000000"));
            }
            assert_eq!(added[1].result, Some(OpResult::Moved));
        } else {
            assert!(added.is_empty(), "{case}: unreachable folder must create no op");
            assert_eq!(w.s.f.log(), before_log);
            assert_eq!(refs(&w), before_refs);
        }
        assert_eq!(w.s.remote_refs(), remote, "{case}");
        assert!(!oplog::lock_path_in(oplog_files::Files::at(&w.s.f.common).store(), &wuji_types::LockName::Folders).unwrap().exists());
        eprintln!("sweep presence case passed: {case}");
    }
}

#[cfg(unix)]
#[test]
fn sweep_leaves_a_folder_it_cannot_read_and_names_it_unreadable() {
    use crate::json::Value;

    let w = World::new();
    let folder = fs::canonicalize(&w.s.f.request).unwrap();
    write(&folder, "target/out", b"kept build");
    let before = observe(&w);
    let denied = DeniedAccess::new(&folder);
    let io = match fs::read_dir(&folder) {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => e.to_string(),
        _ => panic!("this test needs a non-root user: read_dir on the folder did not answer PermissionDenied"),
    };
    let why = format!("{}: {io}", folder.display());
    let r = app(&w, &["sweep", "--idle-days", "0"], 0, "nothing-to-sweep");
    drop(denied);
    assert_eq!(r.strings("lines"), &[
        format!("left unreadable folder {}: {why}", folder.display()),
        "nothing to sweep".into(),
        "freed 0 bytes of build dirs".into(),
    ]);
    assert_eq!(r.items("unreadable"), &[Value::Object(vec![
        ("path".into(), Value::Text(folder.display().to_string())),
        ("why".into(), Value::Text(why)),
    ])]);
    assert_eq!(r.text("next"), "make each readable by this user, then sweep again");
    assert!(r.strings("removed").is_empty()); assert_eq!(r.number("freed_bytes"), 0);
    assert_eq!(fs::read(folder.join("target/out")).unwrap(), b"kept build");
    assert_eq!(observe(&w), before);
    let r = app(&w, &["sweep", "--idle-days", "0"], 0, "swept");
    assert_eq!(r.strings("removed"), &[folder.join("target").display().to_string()]);
}

struct SweepRequest { path: PathBuf, listed: PathBuf, admin: PathBuf, branch: String, snapshot: String }

/// A request at its zone's exact tip is already joined; a real snapshot ref makes its deletion observable.
fn sweep_request(w: &World, name: &str, parent: &Path) -> SweepRequest {
    let path = parent.join(format!("sweep-{name}"));
    app(w, &["folder", "request", "core", name, path.to_str().unwrap(), "--paths", "src", "sub"], 0, "made");
    let branch = format!("refs/heads/req/core/{name}");
    let snapshot = format!("refs/wuji/snap/core/{name}");
    assert_eq!(ref_at(w, &branch), ref_at(w, "refs/heads/zone/core"));
    raw(&w.s.f.git, &["update-ref", &snapshot, w.s.f.base.as_str()]);
    let listed = fs::canonicalize(&path).unwrap();
    let admin = w.s.f.git.git_dir(&path).unwrap();
    SweepRequest { path, listed, admin, branch, snapshot }
}
