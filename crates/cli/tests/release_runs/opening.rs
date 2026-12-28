use wuji_api::GitRepo;

use crate::fixture::{answer, command, feature, local, ready, remote_ref, CANDIDATE, DEVELOP};

#[test]
fn opens_a_line_then_repeats_without_moving_refs() {
    let (f, start) = ready();
    let base = f.base.as_str();
    assert_eq!(crate::fixture::protected(&f), vec![
        start.clone(), start.clone(), base.to_owned(), base.to_owned(),
        String::new(), String::new(), base.to_owned(), base.to_owned(),
    ]);
    let old_main = local(&f, "refs/heads/main");
    let old_develop = local(&f, "refs/heads/develop");
    let opened = feature(&f, 0, "opened");
    assert_eq!(opened["version"], "3.3");
    assert_eq!(opened["policy_commit"], start);
    assert_eq!(opened["roles"].as_array().unwrap().len(), 2);
    for (role, name, branch) in [("develop", "develop-3.3.x", DEVELOP), ("candidate", "candidate-3.3.x", CANDIDATE)] {
        let entry = opened["roles"].as_array().unwrap().iter().find(|v| v["role"] == role).unwrap();
        assert_eq!(entry["name"], name);
        assert_eq!(entry["start"], start);
        assert_eq!(local(&f, branch), start);
        assert_eq!(remote_ref(&f, "origin", branch), start);
    }
    assert_eq!(opened["created"].as_array().unwrap().len(), 4);
    assert!(opened["reason"].is_null());
    let repeated = feature(&f, 0, "already-open");
    assert_eq!(repeated["created"].as_array().map_or(0, Vec::len), 0);
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(local(&f, branch), start);
        assert_eq!(remote_ref(&f, "origin", branch), start);
    }
    assert_eq!(local(&f, "refs/heads/main"), old_main);
    assert_eq!(local(&f, "refs/heads/develop"), old_develop);
}

#[test]
fn simultaneous_new_line_runs_both_succeed_and_leave_the_expected_refs() {
    let (f, start) = ready();
    let args = ["add-release", "--feature", "--actor", "test", "--json"];
    let protected = crate::fixture::protected(&f);
    let a = f.command(f.git.repo(), &args).spawn().unwrap();
    let b = f.command(f.git.repo(), &args).spawn().unwrap();
    for output in [a.wait_with_output().unwrap(), b.wait_with_output().unwrap()] {
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(report["outcome"] == "opened" || report["outcome"] == "already-open");
    }
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(local(&f, branch), start);
        assert_eq!(remote_ref(&f, "origin", branch), start);
    }
    assert_eq!(crate::fixture::protected(&f), protected);
}

#[test]
fn releases_reports_record_whole_then_not_whole() {
    let (f, start) = ready();
    feature(&f, 0, "opened");
    for whole in [true, false] {
        if !whole {
            let dir = f.root.join("origin.git");
            crate::support::raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "update-ref", "-d", CANDIDATE]);
        }
        let output = command(&f, &["releases", "--actor", "test", "--json"]);
        crate::json::read(output.clone(), "releases", 0);
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["policy_commit"], start);
        let line = &report["lines"][0];
        assert_eq!(line["version"], "3.3");
        assert_eq!(line["whole"], whole);
        let role = line["roles"].as_array().unwrap().iter().find(|v| v["role"] == "candidate").unwrap();
        assert_eq!(role["name"], "candidate-3.3.x");
        let store = role["stores"].as_array().unwrap().iter().find(|v| v["store"] == "origin").unwrap();
        if whole { assert_eq!(store["id"], start); } else { assert!(store["id"].is_null()); }
    }
}

#[test]
fn remote_without_atomic_push_is_left_unchanged() {
    let (f, _) = ready();
    let dir = f.root.join("origin.git");
    crate::support::raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "config", "receive.advertiseAtomic", "false"]);
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 5, "push-failed");
    let reason = report["reason"].as_str().unwrap();
    assert!(reason.contains("--atomic"), "{reason}");
    assert!(!reason.contains("the push to"), "{reason}");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), "");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
}

#[test]
fn unreadable_second_remote_before_any_start_id_retries_the_command_as_given() {
    let (f, _) = ready();
    crate::fixture::remote(&f, "mirror");
    crate::fixture::commit_policy(&f, &crate::fixture::policy("\"origin\", \"mirror\""));
    let missing = f.root.join("missing.git");
    crate::support::raw(&f.git, &["remote", "set-url", "mirror", missing.to_str().unwrap()]);
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 5, "remote-unreachable");
    assert!(report["policy_commit"].is_null());
    assert_eq!(report["next"], "ccwuji add-release --feature --json --actor test");
    assert_eq!(report["lines"], serde_json::json!(["mirror could not be read"]));
    for (name, reachable) in [("origin", true), ("mirror", false)] {
        let store = report["stores"].as_array().unwrap().iter().find(|store| store["store"] == name).unwrap();
        assert_eq!(store["reachable"], reachable, "{name}");
        for branch in [DEVELOP, CANDIDATE] {
            assert_eq!(remote_ref(&f, name, branch), "", "{name}: {branch}");
        }
    }
}

#[test]
fn second_remote_failure_then_retry_writes_only_the_second_remote() {
    let (f, _) = ready();
    crate::fixture::remote(&f, "mirror");
    let policy = crate::fixture::commit_policy(&f, &crate::fixture::policy("\"origin\", \"mirror\""));
    let start = local(&f, "refs/heads/develop");
    let mirror = f.root.join("mirror.git");
    crate::support::raw(&f.git, &["--git-dir", mirror.to_str().unwrap(), "config", "receive.advertiseAtomic", "false"]);
    let first = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 5, "push-failed");
    assert_eq!(first["policy_commit"], policy);
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(remote_ref(&f, "origin", branch), start);
        assert_eq!(remote_ref(&f, "mirror", branch), "");
    }
    crate::support::raw(&f.git, &["--git-dir", mirror.to_str().unwrap(), "config", "receive.advertiseAtomic", "true"]);
    let second = answer(command(&f, &["add-release", "--version", "3.3", "--from", &start, "--policy-at", &policy, "--actor", "test", "--json"]), "add-release", 0, "opened");
    let created = second["created"].as_array().unwrap();
    assert_eq!(created.len(), 2);
    assert!(created.iter().all(|item| item["store"] == "mirror" && item["id"] == start));
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(remote_ref(&f, "origin", branch), start);
        assert_eq!(remote_ref(&f, "mirror", branch), start);
    }
}

#[test]
fn uninit_removes_killed_release_scratch_refs_with_other_wuji_refs() {
    let f = crate::support::Fixture::plain();
    crate::fixture::remote(&f, "origin");
    crate::support::raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
    crate::support::raw(&f.git, &["branch", "integration", "main"]);
    crate::support::raw(&f.git, &["checkout", "-q", "--detach"]);
    let binary = std::path::Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap();
    let path = std::env::join_paths(std::iter::once(binary.to_path_buf()).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let init = f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--floor-bytes", "0", "--replace"]).env("PATH", path).output().unwrap();
    crate::json::read(init, "init", 0);
    let scratch = "refs/wuji/release-scratch/killed/origin/develop-3.3.x";
    let other = "refs/wuji/squash/test";
    for branch in [scratch, other] {
        crate::support::raw(&f.git, &["update-ref", branch, f.base.as_str()]);
        assert_eq!(local(&f, branch), f.base.as_str());
    }
    crate::json::check(command(&f, &["uninit", "--actor", "test", "--json"]), "uninit", 0, "removed");
    assert_eq!(local(&f, scratch), "");
    assert_eq!(local(&f, other), "");
}

#[test]
fn first_ever_release_line_is_opened() {
    let (f, start) = ready();
    let origin = f.root.join("origin.git");
    for branch in ["refs/heads/develop-3.2.x", "refs/heads/candidate-3.2.x"] {
        crate::support::raw(&f.git, &["update-ref", "-d", branch]);
        crate::support::raw(&f.git, &["--git-dir", origin.to_str().unwrap(), "update-ref", "-d", branch]);
    }
    let report = feature(&f, 0, "opened");
    assert_eq!(report["version"], "3.3");
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(local(&f, branch), start);
        assert_eq!(remote_ref(&f, "origin", branch), start);
    }
}
