// The wrong-argument-count usage case is in run_need_tests.rs.
use crate::{json::{check, Value}, need_fixture::Need, observe::*, support::*};

fn path_item(report: &crate::json::Report, path: &str, added: bool, gap: bool) {
    let [Value::Object(item)] = report.items("paths") else { panic!("expected one path item") };
    assert!(item.contains(&("path".into(), Value::Text(path.into()))));
    assert!(item.contains(&("added".into(), Value::Bool(added))));
    assert!(item.contains(&("gap".into(), Value::Bool(gap))));
}
use oplog::{with_lock, KillPidProbe, LockName};
use std::{fs, path::PathBuf, time::Duration};

#[test]
fn need_expands_real_cone_records_gap_and_repeats_once_with_status_next() {
    // ccwuji need -> join lock/recover -> folders::need_waiting -> actual sparse cone/record -> read_status next.
    let n = Need::new(); let refs = raw(&n.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let first = n.report(&["--json", "need", "sub/"], 0, "needed");
    path_item(&first, "sub", true, true);
    assert_eq!(n.paths(), vec!["sub"]); assert_eq!(fs::read(n.folder.join("sub/keep")).unwrap(), b"keep\n");
    let records = folders::need_records(&n.f.git).unwrap().records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].actor, "core/need");
    assert_eq!(records[0].path, "sub");
    assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), vec![PathBuf::from("src"), PathBuf::from("sub")]);
    // A fresh folder: its branch at its base and its tree the tip's, so it reads saved with no work yet.
    let current = status_at(&n.f, &n.folder, "saved");
    assert_eq!(current.strings("gaps"), &["sub"]); assert_eq!(first.text("next"), current.text("next"));
    assert_eq!(raw(&n.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    let old = before(&n.f, &n.folder);
    let repeat = n.report(&["--json", "need", "sub"], 0, "already-done");
    path_item(&repeat, "sub", false, true); assert_eq!(repeat.text("next"), current.text("next"));
    assert_eq!(n.paths(), vec!["sub"]); assert_eq!(before(&n.f, &n.folder), old);
    assert!(!n.f.lock_path().exists());
}

#[test]
fn need_bad_or_absent_paths_refuse_before_record_cone_or_refs_change() {
    for (paths, items) in [
        (&["../x"][..], &["../x"][..]),
        (&["/absolute"][..], &["/absolute"][..]),
        (&["not-present"][..], &["not-present"][..]),
        (&["not-present/"][..], &["not-present/"][..]),
        (&["not-present/", "not-present"][..], &["not-present/"][..]),
        (&["/", ""][..], &["/", ""][..]),
    ] {
        let row = format!("{paths:?}");
        let n = Need::new(); let old = before(&n.f, &n.folder);
        let cone = n.f.git.sparse_list(&n.folder).unwrap();
        let args: Vec<&str> = ["--json", "need"].into_iter().chain(paths.iter().copied()).collect();
        let report = n.report(&args, 3, "refused");
        let refused: Vec<&[(String, Value)]> = report.items("refused_paths").iter()
            .map(|item| match item { Value::Object(fields) => fields.as_slice(), _ => panic!("{row}: not an object") })
            .collect();
        assert_eq!(refused.len(), items.len(), "{row}");
        for (fields, path) in refused.iter().zip(items) {
            assert!(fields.contains(&("path".into(), Value::Text(path.to_string()))), "{row}: {path}");
        }
        assert_eq!(report.strings("lines").len(), items.len() + 1, "{row}");
        if items[0].starts_with("not-present") {
            let why = format!("{} is not in the repository at the folder's commit {}", items[0], n.f.base);
            assert_eq!(report.strings("lines"), &[why.clone(), "nothing changed".into()], "{row}");
            assert_eq!(report.text("commit"), n.f.base.as_str(), "{row}");
            assert!(refused[0].contains(&("why".into(), Value::Text(why))), "{row}");
        }
        assert_eq!(before(&n.f, &n.folder), old, "{row}"); assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone, "{row}");
        assert!(!n.folder.join("sub/keep").exists(), "{row}"); assert!(!n.f.lock_path().exists(), "{row}");
    }
}

#[test]
fn need_dot_is_refused_by_name_as_the_whole_tree() {
    for (paths, expected) in [
        (&["."][..], "need path \".\" is \".\", the whole tree: need adds a path inside the tree\nnothing changed"),
        (&["./"][..], "need path \"./\" is \".\", the whole tree: need adds a path inside the tree\nnothing changed"),
        (&[".//"][..], "need path \".//\" is \".\", the whole tree: need adds a path inside the tree\nnothing changed"),
        (&["./", "."][..], "need path \"./\" is \".\", the whole tree: need adds a path inside the tree\nnothing changed"),
    ] {
        let path = paths.join(" ");
        let n = Need::new();
        let old = before(&n.f, &n.folder);
        let cone = n.f.git.sparse_list(&n.folder).unwrap();
        let args: Vec<&str> = ["--json", "need"].into_iter().chain(paths.iter().copied()).collect();
        let report = n.report(&args, 3, "refused");
        assert_eq!(before(&n.f, &n.folder), old, "{path}");
        assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone, "{path}");
        assert!(!n.f.lock_path().exists(), "{path}");
        assert_eq!(report.lines(), expected, "{path}");
        assert_eq!(report.items("refused_paths").len(), 1, "{path}");
        assert_eq!(report.text("owner"), "this request", "{path}");
        assert_eq!(report.text("next"), "ccwuji need with paths the repository holds at this folder's commit", "{path}");
    }
}

#[test]
fn need_live_join_lock_refuses_without_changing_the_record() {
    // Real live parent join lock -> child need: the outer join lock refusal path.
    let n = Need::new(); oplog::recover(&n.f.git, &n.f.common).unwrap();
    crate::support::join_wait(&n.f.common, 0);
    let old = before(&n.f, &n.folder);
    let output = with_lock(&n.f.git, &n.f.common, &LockName::Join("core".into()), "held-for-need-validation",
        &KillPidProbe, || Ok::<_, std::io::Error>(n.f.command(&n.folder, &["--json", "need", "sub"]).output().unwrap()))
        .unwrap();
    let report = check(output, "need", 4, "busy");
    assert!(report.lines().contains("held-for-need-validation"));
    assert!(report.lines().contains(&std::process::id().to_string()));
    assert_eq!(before(&n.f, &n.folder), old); assert!(!n.folder.join("sub/keep").exists());
    assert!(!n.f.lock_path().exists());
}

#[test]
fn need_missing_zone_ref_refuses_without_expanding_the_cone_or_record() {
    // read_branch_tips header: missing zone is a need refusal with nothing changed, not a partial successful need.
    let n = Need::new(); raw(&n.f.git, &["update-ref", "-d", ZONE]);
    let old = before(&n.f, &n.folder); let cone = n.f.git.sparse_list(&n.folder).unwrap();
    let report = n.report(&["--json", "need", "sub"], 3, "refused");
    assert_eq!(report.text("owner"), "the zone's coordinator");
    assert_eq!(report.lines(), format!("the branch {ZONE} does not exist"));
    assert_eq!(before(&n.f, &n.folder), old, "a missing prerequisite must not silently complete need");
    assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone); assert!(!n.folder.join("sub/keep").exists());
}

#[test]
fn need_with_a_request_name_no_branch_can_carry_fails_in_the_clis_words() {
    let n = Need::new();
    let record = record_path(&n.f, &n.folder);
    let original = fs::read_to_string(&record).unwrap();
    assert_eq!(original.matches("\"request\":\"need\"").count(), 1);
    let changed = original.replace("\"request\":\"need\"", "\"request\":\"has space\"");
    assert_eq!(folders::record::decode_folder_record(&changed).unwrap().request.as_deref(), Some("has space"));
    fs::write(&record, changed).unwrap();
    let old = before(&n.f, &n.folder);
    let cone = n.f.git.sparse_list(&n.folder).unwrap();

    let report = n.report(&["--json", "need", "sub"], 5, "failed");
    assert!(report.strings("lines")
        .contains(&"request has space in zone core is not a name a branch can carry".to_string()));
    assert!(report.strings("lines").iter().all(|line| !line.contains("request name \"has space\"")));
    assert_eq!(before(&n.f, &n.folder), old);
    assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone);
    assert!(!n.folder.join("sub/keep").exists());
    assert!(!n.f.lock_path().exists());
}

#[test]
fn need_unborn_head_is_refused_without_record_or_cone_changes() {
    // Public request folder whose symbolic HEAD no longer resolves; read_need_paths' HEAD refusal.
    let n = Need::new(); raw(&n.f.git, &["update-ref", "-d", "refs/heads/req/core/need"]);
    let old = before(&n.f, &n.folder); let cone = n.f.git.sparse_list(&n.folder).unwrap();
    let report = n.report(&["--json", "need", "sub"], 3, "refused");
    assert_eq!(report.text("owner"), "the folder's HEAD");
    assert_eq!(report.text("next"), "check out the request's branch in the folder, then repeat the same command");
    assert_eq!(report.strings("lines"), &[format!("HEAD of the folder {} has no commit", n.folder.display())]);
    assert_eq!(before(&n.f, &n.folder), old); assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone);
    assert!(!n.folder.join("sub/keep").exists()); assert!(!n.f.lock_path().exists());
}

#[test]
fn need_attempt_folder_is_refused_without_mutation() {
    let f = Fixture::new(); let attempts = f.root.join("attempts");
    oplog::recover(&f.git, &f.common).unwrap();
    folders::make_attempts_waiting(&setup(&f.git, &attempts), "core", "task", &["src".into()], 1, Duration::ZERO)
        .unwrap();
    let folder = attempts.join("try-1"); let old = before(&f, &folder);
    check(f.command(&folder, &["--json", "need", "sub"]).output().unwrap(), "need", 3, "refused");
    assert_eq!(before(&f, &folder), old);
}

// A git shim script: testkit's #!/bin/sh shim must run as `git` to refuse the sparse add.
#[cfg(unix)]
#[test]
fn need_sparse_add_failure_reports_failure_and_repeat_finishes_the_recorded_path() {
    // Folders writes its durable needed_paths first: a failed sparse-add must not lose it; repeat completes it.
    let n = Need::new(); let dir = n.f.common.join("need-git-shim"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_shim(&dir, b"if has_arg sparse-checkout \"$@\" && has_arg add \"$@\"; then\n  printf \
        'fixture sparse add refused\\n' >&2; exit 73\nfi\nexec \"$real_git\" \"$@\"\n").unwrap();
    let output = n.f.command(&n.folder, &["--json", "need", "sub"])
        .env("PATH", testkit::path_with_first(&dir)).output().unwrap();
    let report = check(output, "need", 5, "failed"); assert!(report.lines().contains("fixture sparse add refused"));
    assert_eq!(n.paths(), vec!["sub"]); assert!(!n.folder.join("sub/keep").exists());
    assert!(!n.f.lock_path().exists());
    let repeated = n.report(&["--json", "need", "sub"], 0, "already-done");
    path_item(&repeated, "sub", false, true);
    assert_eq!(fs::read(n.folder.join("sub/keep")).unwrap(), b"keep\n"); assert_eq!(n.paths(), vec!["sub"]);
}
