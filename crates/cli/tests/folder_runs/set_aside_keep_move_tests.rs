// codechi:test rit
use std::{fs, process::{Command, Output}};
use super::set_aside_support::{git, Fixture};
use crate::json;
use wuji_api::GitRefs;

fn staged_request() -> Fixture {
    let f = Fixture::new(false);
    f.attempts();
    let file = f.request.join("src/file");
    fs::write(&file, "staged\n").unwrap();
    git(&f.request, &["add", "src/file"]);
    fs::write(file, "base\n").unwrap();
    f
}

fn assert_move_refused(f: &Fixture, out: Output, first_line: &str) {
    let report = json::check(out, "folder", 3, "refused");
    assert_eq!(report.text("owner"), "this request's folder");
    assert_eq!(report.strings("lines"), [
        first_line,
        "the request folder could not move; these files stand in the way:",
        "  src/file",
        "the request branch already stands at attempt 2's tip; ccwuji folder keep 2 finishes the move",
    ]);
    assert_eq!(report.text("next"), "move those files out of the way, then ccwuji folder keep 2");
    assert!(report.strings("set_aside_left").is_empty());
    for n in 1..=2 { f.assert_clean(&f.tries.join(format!("try-{n}"))); }
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"base\n");
    let staged = Command::new("git").current_dir(&f.request).args(["show", ":src/file"]).output().unwrap();
    assert!(staged.status.success(), "{staged:?}");
    assert_eq!(staged.stdout, b"staged\n");
}

#[test]
fn set_aside_keep_move_refused_after_keep() {
    let f = staged_request();
    let old = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    let tip = f.git.read_ref("refs/heads/try/core/task/2").unwrap().unwrap();
    let out = f.run(&f.request, &["folder", "keep", "2"]);
    let first = format!("kept attempt 2: the request branch moved from {} to {}; the attempt folders are removed", old.as_str(), tip.as_str());
    assert_move_refused(&f, out, &first);
    assert_eq!(f.git.read_ref("refs/heads/req/core/task").unwrap(), Some(tip));
}

#[cfg(unix)]
#[test]
fn set_aside_keep_move_refused_and_lock_release_failed() {
    use crate::support::with_store;
    let f = staged_request();
    let old = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    let tip = f.git.read_ref("refs/heads/try/core/task/2").unwrap().unwrap();
    let lock = with_store(&f.common, |store| {
        oplog::lock_path_in(store, &wuji_types::LockName::Join("core".into()))
    }).unwrap();
    let out = f.run_lock_lost(&f.request, &["folder", "keep", "2"], &lock);
    let report = json::check(out, "folder", 3, "refused");
    assert_eq!(report.text("owner"), "this request's folder");
    let why = "the lock was not released, so nothing was deleted";
    let items = report.items("set_aside_left");
    assert_eq!(items.len(), 2);
    let paths: Vec<_> = items.iter().map(|item| {
        let json::Value::Object(fields) = item else { panic!("{item:?}") };
        assert_eq!(fields.len(), 2);
        assert!(fields.contains(&("why".into(), json::Value::Text(why.into()))));
        match &fields.iter().find(|(key, _)| key == "path").unwrap().1 {
            json::Value::Text(path) => path.clone(), other => panic!("path: {other:?}"),
        }
    }).collect();
    assert_eq!(report.strings("lines"), &[
        format!("kept attempt 2: the request branch moved from {} to {}; the attempt folders are removed", old.as_str(), tip.as_str()),
        "the request folder could not move; these files stand in the way:".into(),
        "  src/file".into(),
        "the request branch already stands at attempt 2's tip; ccwuji folder keep 2 finishes the move".into(),
        format!("its files set aside at {} were not all deleted: {why}", paths[0]),
        format!("its files set aside at {} were not all deleted: {why}", paths[1]),
    ]);
    assert_eq!(report.text("next"), "move those files out of the way, then ccwuji folder keep 2, then ccwuji sweep");
    assert_eq!(f.git.read_ref("refs/heads/req/core/task").unwrap(), Some(tip));
    for (n, path) in paths.iter().enumerate() {
        assert_eq!(fs::read(std::path::Path::new(path).join("src/file")).unwrap(), format!("attempt {}\n", n + 1).as_bytes());
    }
    let sweep = json::read(f.run(&f.repo.path, &["sweep"]), "sweep", 0);
    let mut swept = sweep.strings("set_aside").to_vec();
    swept.sort();
    let mut expected = paths.clone();
    expected.sort();
    assert_eq!(swept, expected);
    for path in &paths { assert!(!std::path::Path::new(path).exists()); }
}

#[test]
fn set_aside_keep_move_refused_again() {
    let f = staged_request();
    let old = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    let tip = f.git.read_ref("refs/heads/try/core/task/2").unwrap().unwrap();
    let _ = f.run(&f.request, &["folder", "keep", "2"]);
    let out = f.run(&f.request, &["folder", "keep", "2"]);
    let first = format!("attempt 2 was kept before: the request branch had moved from {} to {}", old.as_str(), tip.as_str());
    assert_move_refused(&f, out, &first);
    assert_eq!(f.git.read_ref("refs/heads/req/core/task").unwrap(), Some(tip));
}

#[test]
fn set_aside_keep_move_finished_after_clearing_change() {
    let f = staged_request();
    let old = f.git.read_ref("refs/heads/req/core/task").unwrap().unwrap();
    let _ = f.run(&f.request, &["folder", "keep", "2"]);
    // The request branch (the folder's HEAD) is at the kept tip now, so the index is cleared to the old tip's file,
    // the tree the folder's files still hold.
    git(&f.request, &["reset", "-q", old.as_str(), "--", "src/file"]);
    let out = f.run(&f.request, &["folder", "keep", "2"]);
    json::check(out, "folder", 0, "already-done");
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"attempt 2\n");
}
