// codechi:test rit
use wuji_system::System;
use crate::{json, support::{fixture_partners::{partners, text, Partners}, raw, REQUEST, SNAP, ZONE}};
use oplog::KillPidProbe;
#[cfg(unix)]
use wuji_api::GitFolder;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{LockName, LockRecord};
use std::fs;
// A signal: only the tests that SIGKILL ccwuji at testkit's #!/bin/sh git shim use these.
#[cfg(unix)]
use {crate::support::CHILD_ENV, std::{os::unix::process::ExitStatusExt, process::{Command, Stdio}}, testkit::KillPoint};

#[test]
fn zone_folder_follows_partner_zone_joined() {
    let f = Partners::new();
    f.set();
    let zone = f.repo.path.join("zone-folder");
    json::check(f.command(&f.repo.path, &["--actor", "harness", "--json", "folder", "zone", "core", zone.to_str().unwrap()]), "folder", 0, "made");
    let before = f.zone();
    f.commit_request("src/core/c.txt", b"request work\n");
    json::check(f.app("join"), "join", 0, "joined");
    let after = f.zone();
    assert_ne!(before, after);
    assert_eq!(f.tip(REQUEST), after);
    assert_eq!(fs::read(zone.join("src/core/c.txt")).unwrap(), b"request work\n");
}

macro_rules! partner_join_request_move_refused_case {
    ($name:ident, $obstructed:expr) => {
        #[test]
        fn $name() {
            let f = Partners::new();
            f.advance("refs/heads/zone/web", &[("Cargo.toml", b"partner content\n")]);
            f.set();
            let zone = f.repo.path.join("zone-folder");
            json::check(f.command(&f.repo.path, &["--actor", "harness", "--json", "folder", "zone", "core", zone.to_str().unwrap()]), "folder", 0, "made");
            let before = f.zone();
            fs::write(f.request.join("src/core/c.txt"), b"request work\n").unwrap();
            if $obstructed { fs::write(zone.join("src/core/c.txt"), b"zone local edit\n").unwrap(); }
            // The save snapshots before its pre-commit hook; the hook adds an edit that obstructs the later move.
            crate::support::write_hook(&f.git.common_dir().unwrap(), "pre-commit", b"#!/bin/sh\nprintf 'request local edit\\n' > Cargo.toml\n");
            let report = json::read(f.app("join"), "join", 3);
            let after = f.zone();
            assert_ne!(before, after);
            assert_eq!(f.tip(REQUEST), after);
            assert_eq!(fs::read(f.request.join("Cargo.toml")).unwrap(), b"request local edit\n");
            let line = format!("zone folder {} not moved: local changes are in the way at src/core/c.txt", zone.display());
            if $obstructed {
                assert_eq!(fs::read(zone.join("src/core/c.txt")).unwrap(), b"zone local edit\n");
                assert!(report.strings("lines").contains(&line), "{:?}", report.strings("lines"));
                assert_eq!(report.text("owner"), "the zone's coordinator");
                assert_eq!(report.text("next"), format!("move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and leave the index as it is; then ccwuji folder refresh {} --actor <name>; and in the request folder: move those files out of the way, then ccwuji join", zone.display()));
            } else {
                assert_eq!(fs::read(zone.join("src/core/c.txt")).unwrap(), b"request work\n");
                assert!(!report.strings("lines").iter().any(|line| line.starts_with(&format!("zone folder {} not moved:", zone.display()))));
                assert_eq!(report.text("owner"), "this request's folder");
                assert_eq!(report.text("next"), "move those files out of the way, then ccwuji join");
            }
        }
    };
}
partner_join_request_move_refused_case!(partner_join_request_move_refused_zone_clean, false);
partner_join_request_move_refused_case!(partner_join_request_move_refused_zone_obstructed, true);

#[test]
fn join_with_request_partner_rebases_then_joins_only_own_work() {
    let f = Partners::new();
    json::check(f.cut(&["web", "--with", "web"]), "folder", 0, "made");
    fs::write(f.request.join("src/core/c.txt"), b"core request work\n").unwrap();
    json::check(f.command(&f.request, &["--json", "save", "Save core work"]), "save", 0, "saved");
    let own = f.git.commit_info(&f.tip(REQUEST)).unwrap();

    let web_request = f.repo.path.join("web-request");
    json::check(f.command(&f.repo.path, &["--actor", "harness", "--json", "folder", "request", "web", "r2",
        web_request.to_str().unwrap(), "--paths", "web"]), "folder", 0, "made");
    fs::write(web_request.join("web/w.txt"), b"web request work\n").unwrap();
    json::check(f.command(&web_request, &["--json", "save", "Save web work"]), "save", 0, "saved");
    let web_tip = f.tip("refs/heads/req/web/r2");

    let join = ["--json", "join", "--with", "web/r2"];
    json::check(f.command(&f.request, &join), "join", 0, "rebased");
    assert_eq!(fs::read(f.request.join("src/core/c.txt")).unwrap(), b"core request work\n");
    assert_eq!(fs::read(f.request.join("web/w.txt")).unwrap(), b"web request work\n");
    let status = json::read(f.app("status"), "status", 0);
    let [json::Value::Object(partner)] = status.items("partners") else { panic!("expected one partner") };
    for (key, value) in [("zone", "web"), ("request", "r2"), ("tip", web_tip.as_str())] {
        assert!(partner.contains(&(key.into(), json::Value::Text(value.into()))), "missing {key}");
    }

    json::check(f.command(&f.request, &join), "join", 0, "joined");
    let zone = f.zone();
    let joined = f.git.commit_info(&zone).unwrap();
    assert_eq!(joined.parents, vec![f.base.clone()]);
    assert_eq!(joined.message, own.message);
    assert_eq!(raw(&f.git, &["show", &format!("{zone}:src/core/c.txt")]), b"core request work\n");
    assert_eq!(raw(&f.git, &["show", &format!("{zone}:web/w.txt")]), b"web base\n");
}

#[test]
fn join_with_refusals_are_usage() {
    let f = Partners::new(); f.set();
    let cases: &[&[&str]] = &[
        &["--with", "core"],
        &["--with", "core/x"],
        &["--with", "web", "--with", "web/r2"],
        &["--with"],
        &["unexpected"],
    ];
    let mut failed = Vec::new();
    for case in cases {
        let result = std::panic::catch_unwind(|| {
            let mut args = vec!["--json", "join"];
            args.extend_from_slice(case);
            let report = json::check(f.command(&f.request, &args), "join", 2, "usage");
            assert!(report.text("next").contains("ccwuji join [--with <zone>|<zone>/<request>]..."));
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn join_with_unknown_zone_is_refused_with_nothing_moved() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let (request, zone) = (f.tip(REQUEST), f.zone());
    let common = f.git.common_dir().unwrap();
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog::host_name().unwrap(), key: "partner-join-holder".into(), since: 123 };
    let held = oplog::acquire_lock(&common, &LockName::Join("core".into()), &holder, &KillPidProbe).unwrap();
    let lock = common.join("wuji/locks/join-core.lock");
    let lock_bytes = fs::read(&lock).unwrap();
    let report = json::check(f.command(&f.request, &["--json", "join", "--with", "nowhere"]), "join", 3, "refused");
    assert!(report.text("next").contains("ccwuji zone set nowhere=<path>[,<path>...] --add"), "{}", report.text("next"));
    assert_eq!(f.tip(REQUEST), request); assert_eq!(f.zone(), zone);
    assert_eq!(fs::read(&lock).unwrap(), lock_bytes);
    oplog::release_lock(&held).unwrap();
    assert!(!lock.exists());
}

#[test]
fn join_nothing_beyond_partners_is_refused_and_moves_nothing() {
    let f = Partners::new(); let merge = f.set();
    f.commit_request("src/core/c.txt", b"changed\n");
    fs::write(f.request.join("src/core/c.txt"), b"core base\n").unwrap();
    json::check(f.command(&f.request, &["--json", "save", "Put core back"]), "save", 0, "saved");
    let (request, zone, web) = (f.tip(REQUEST), f.zone(), f.tip("refs/heads/zone/web"));
    let git_dir = f.git.git_dir(&f.request).unwrap();
    let record = folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap();
    let snapshot = f.git.read_ref(SNAP).unwrap();

    let report = json::read(f.app("join"), "join", 3);
    assert_eq!(report.text("outcome"), "nothing-to-join");
    assert_eq!(report.strings("lines"), [
        "core/task changes nothing beyond its partners web",
        "nothing was joined; its commits and snapshots are kept",
    ]);
    assert_eq!(report.text("owner"), "core/task");
    assert_eq!(report.text("next"), "check that the folder's own work is saved (ccwuji status), then ccwuji join");
    let base = report.object("base");
    assert_eq!(base.len(), 2);
    assert!(base.contains(&("commit".into(), json::Value::Text(merge.as_str().into()))));
    let Some((_, json::Value::Items(partners))) = base.iter().find(|(key, _)| key == "partners") else { panic!("expected base partners") };
    let [json::Value::Object(partner)] = partners.as_slice() else { panic!("expected one partner") };
    assert_eq!(partner.len(), 2);
    assert!(partner.contains(&("zone".into(), json::Value::Text("web".into()))));
    assert!(partner.contains(&("tip".into(), json::Value::Text(f.web.as_str().into()))));

    assert_eq!(f.tip(REQUEST), request);
    assert_eq!(f.zone(), zone);
    assert_eq!(f.tip("refs/heads/zone/web"), web);
    assert_eq!(folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap(), record);
    assert_eq!((record.base, record.partners.len()), (merge, 1));
    assert_eq!(f.git.read_ref(SNAP).unwrap(), snapshot);
}

#[test]
fn partner_join_unmoved_replays_only_request_and_repeats() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    json::check(f.app("join"), "join", 0, "joined");
    let tip = f.zone();
    assert_eq!(f.git.commit_info(&tip).unwrap().parents, vec![f.base.clone()]);
    assert_eq!(raw(&f.git, &["show", &format!("{tip}:web/w.txt")]), b"web base\n");
    assert_eq!(f.tip(REQUEST), tip);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert!(status.flag("saved")); assert!(status.flag("joined"));
    assert_eq!(status.text("base"), f.base.as_str());
    assert!(body.contains("\"partners\":[]"));
    json::check(f.app("join"), "join", 0, "joined");
    assert_eq!(f.zone(), tip); assert_eq!(f.tip(REQUEST), tip);
}

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn partner_join_killed_before_folder_move_finishes_on_repeat() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let old = f.tip(REQUEST);
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-join-git-shim"); fs::create_dir(&dir).unwrap();
    // Killed at the first git call, of any verb, once join's join-zone-request Done line is in the op log (the cut
    // logs none): after both refs moved, before the folder record's rewrite and the folder move.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-zone-request".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    // The op log proves the kill point: join's op that moves both refs had finished before the folder move began.
    assert_eq!(oplog::read_op_log(&common).unwrap().records.iter()
        .filter(|r| r.kind == "join-zone-request" && r.phase == wuji_types::OpPhase::Done).count(), 1);
    let tip = f.zone();
    assert_ne!(tip, old); assert_eq!(f.tip(REQUEST), tip);
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&old).unwrap().tree);
    let report = json::check(f.app("join"), "join", 0, "joined");
    assert!(!report.is_null("finished_move_from"));
    assert_eq!(report.text("finished_move_from"), old.as_str());
    assert_eq!(report.text("finished_move_to"), tip.as_str());
    assert_eq!(f.tip(REQUEST), tip); assert_eq!(f.zone(), tip);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&tip).unwrap().tree);
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    assert_eq!(raw(&f.git, &["show", &format!("{tip}:web/w.txt")]), b"web base\n");
    let status = json::read(f.app("status"), "status", 0);
    assert!(status.flag("saved")); assert!(status.flag("joined"));
}

#[cfg(unix)]
#[test]
fn partner_join_killed_before_record_rewrite_finishes_on_repeat() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let old = f.tip(REQUEST);
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-rewrite-git-shim"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-zone-request".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    assert_ne!(f.zone(), old); assert_eq!(f.tip(REQUEST), f.zone());
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.partners.len(), 1);
    json::check(f.app("join"), "join", 0, "joined");
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), f.base.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");
    assert!(!status.flag("partner_moved"));
}

#[cfg(unix)]
#[test]
fn partner_base_recovers_killed_rebase() {
    let f = Partners::new(); let cut_merge = f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-rebase-shim"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    let tip = f.tip(REQUEST); let parents = f.git.commit_info(&tip).unwrap().parents;
    assert_eq!(parents.len(), 1); let merge = &parents[0];
    assert_eq!(f.git.commit_info(merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!((record.base, record.partners.len()), (cut_merge, 1));
    json::read(f.command(&f.request, &["--json", "save", "Finish the killed join."]), "save", 0);
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str()); assert!(body.contains(&partners(&web)), "{body}");
    json::check(f.app("join"), "join", 0, "joined");
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!((record.base, record.partners.len()), (f.base.clone(), 0));
}

#[test]
fn partner_join_remerge_drops_partners_already_in_zone() {
    let f = Partners::new(); f.set();
    raw(&f.git, &["update-ref", ZONE, f.web.as_str()]);
    let zone = f.advance(ZONE, &[]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let out = f.app("join"); let body = text(&out);
    let report = json::check(out, "join", 0, "rebased");
    assert_eq!(report.text("next"), "ccwuji join");
    assert!(!body.contains("\"partners\":"), "{body}");
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), zone.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");
}

#[test]
fn partner_join_moved_remerges_and_rewrites_record() {
    let f = Partners::new(); f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let report = json::check(f.app("join"), "join", 0, "rebased");
    assert_eq!(report.text("next"), "run the unit tests, then ccwuji join");
    assert_eq!(f.zone(), f.base);
    let tip = f.tip(REQUEST);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    let parents = f.git.commit_info(&tip).unwrap().parents;
    assert_eq!(parents.len(), 1);
    let merge = &parents[0];
    assert_eq!(f.git.commit_info(merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str());
    assert!(body.contains(&partners(&web)), "{body}");
}

#[test]
fn partner_join_undo_restores_cut_boundary_and_rejoin() {
    let f = Partners::new(); let cut_merge = f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    json::check(f.app("join"), "join", 0, "rebased");
    let merge = f.git.commit_info(&f.tip(REQUEST)).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str()); assert!(body.contains(&partners(&web)), "{body}");

    json::check(f.app("undo"), "undo", 0, "undone");
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), cut_merge.as_str()); assert!(body.contains(&partners(&f.web)), "{body}");

    let report = json::check(f.app("join"), "join", 0, "rebased");
    let remerge = f.git.commit_info(&f.tip(REQUEST)).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&remerge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    assert_eq!(report.text("base"), remerge.as_str());
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), report.text("base")); assert!(body.contains(&partners(&web)), "{body}");
}

#[test]
fn partner_join_conflicting_remerge_refuses_without_movement() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    let zone = f.advance(ZONE, &[("Cargo.toml", b"core\n")]);
    let request = f.tip(REQUEST);
    let report = json::check(f.app("join"), "join", 3, "refused");
    assert_eq!(report.text("partner"), "web");
    assert!(report.strings("files").contains(&"Cargo.toml".to_string()));
    assert_eq!(f.zone(), zone); assert_eq!(f.tip(REQUEST), request);
    assert!(!f.git.git_dir(&f.request).unwrap().join("wuji-join.json").exists());
}
