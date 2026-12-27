use std::process::Command;

use wuji_api::GitRepo;

use crate::fixture::{answer, command, local, put_remote, ready, remote_ref, text, CANDIDATE, DEVELOP};
use crate::support::{raw, Fixture};

fn child(f: &Fixture, parent: &str, message: &str) -> String {
    let tree = text(&raw(&f.git, &["rev-parse", &format!("{parent}^{{tree}}") ]));
    text(&raw(&f.git, &["commit-tree", &tree, "-p", parent, "-m", message]))
}

fn state<'a>(report: &'a serde_json::Value, store: &str, name: &str) -> &'a str {
    report["stores"].as_array().unwrap().iter().find(|v| v["store"] == store).unwrap()["branches"]
        .as_array().unwrap().iter().find(|v| v["name"] == name).unwrap()["state"].as_str().unwrap()
}

#[test]
fn record_holds_line_while_local_stale_copy_is_kept_and_absent_sibling_is_filled() {
    let (f, base) = ready();
    let tip = child(&f, &base, "line advanced");
    put_remote(&f, "origin", DEVELOP, &tip);
    put_remote(&f, "origin", CANDIDATE, &tip);
    raw(&f.git, &["update-ref", DEVELOP, &base]);
    let report = answer(command(&f, &["add-release", "--version", "3.3", "--from", &base, "--actor", "test", "--json"]), "add-release", 0, "opened");
    assert_eq!(local(&f, DEVELOP), base);
    assert_eq!(local(&f, CANDIDATE), tip);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), tip);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), tip);
    assert_eq!(state(&report, "local", "develop-3.3.x"), "stale");
}

#[test]
fn record_holds_line_while_divergent_local_copy_is_not_moved() {
    let (f, base) = ready();
    let record = child(&f, &base, "record");
    let copy = child(&f, &base, "copy");
    put_remote(&f, "origin", DEVELOP, &record);
    put_remote(&f, "origin", CANDIDATE, &record);
    raw(&f.git, &["update-ref", DEVELOP, &copy]);
    raw(&f.git, &["update-ref", CANDIDATE, &record]);
    let report = answer(command(&f, &["add-release", "--version", "3.3", "--from", &base, "--actor", "test", "--json"]), "add-release", 0, "already-open");
    assert_eq!(state(&report, "local", "develop-3.3.x"), "divergent");
    assert_eq!(local(&f, DEVELOP), copy);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), record);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), record);
}

#[test]
fn record_branch_not_containing_pin_refuses_without_writes() {
    let (f, base) = ready();
    let pin = child(&f, &base, "pin");
    let unrelated = child(&f, &base, "record");
    put_remote(&f, "origin", DEVELOP, &unrelated);
    answer(command(&f, &["add-release", "--version", "3.3", "--from", &pin, "--actor", "test", "--json"]), "add-release", 3, "pin-conflict");
    assert_eq!(local(&f, DEVELOP), "");
    assert_eq!(local(&f, CANDIDATE), "");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), unrelated);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
}

#[test]
fn no_record_divergent_copy_refuses_without_writes() {
    let (f, base) = ready();
    let pin = child(&f, &base, "pin");
    let copy = child(&f, &base, "copy");
    raw(&f.git, &["update-ref", DEVELOP, &copy]);
    answer(command(&f, &["add-release", "--version", "3.3", "--from", &pin, "--actor", "test", "--json"]), "add-release", 3, "copy-conflict");
    assert_eq!(local(&f, DEVELOP), copy);
    assert_eq!(local(&f, CANDIDATE), "");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), "");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
}

#[test]
fn no_record_stale_copy_stays_while_remote_is_created_at_pin() {
    let (f, base) = ready();
    let pin = child(&f, &base, "pin");
    raw(&f.git, &["update-ref", DEVELOP, &base]);
    let report = answer(command(&f, &["add-release", "--version", "3.3", "--from", &pin, "--actor", "test", "--json"]), "add-release", 0, "opened");
    assert_eq!(state(&report, "local", "develop-3.3.x"), "stale");
    assert_eq!(local(&f, DEVELOP), base);
    assert_eq!(local(&f, CANDIDATE), pin);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), pin);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), pin);
}

#[test]
fn dry_run_does_not_fetch_a_missing_remote_object_or_write_refs() {
    let (f, base) = ready();
    put_remote(&f, "origin", DEVELOP, &base);
    put_remote(&f, "origin", CANDIDATE, &base);
    let dir = f.root.join("origin.git");
    let tree = text(&raw(&f.git, &["rev-parse", &format!("{base}^{{tree}}") ]));
    let remote_commit = text(&raw(&f.git, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "--git-dir", dir.to_str().unwrap(), "commit-tree", &tree, "-p", &base, "-m", "remote only"]));
    raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "update-ref", DEVELOP, &remote_commit]);
    let exists = || Command::new("git").arg("-C").arg(f.git.repo()).args(["cat-file", "-e", &remote_commit]).status().unwrap().success();
    assert!(!exists());
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let objects = raw(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objectname)"]);
    let report = answer(command(&f, &["add-release", "--version", "3.3", "--from", &base, "--dry-run", "--actor", "test", "--json"]), "add-release", 0, "dry-run");
    assert_eq!(state(&report, "origin", "develop-3.3.x"), "unknown");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(raw(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objectname)"]), objects);
    assert!(!exists());
    assert_eq!(remote_ref(&f, "origin", DEVELOP), remote_commit);
}

#[test]
fn record_with_one_branch_creates_its_absent_sibling() {
    let (f, base) = ready();
    put_remote(&f, "origin", DEVELOP, &base);
    let report = answer(command(&f, &["add-release", "--version", "3.3", "--from", &base, "--actor", "test", "--json"]), "add-release", 0, "opened");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), base);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), base);
    assert_eq!(local(&f, DEVELOP), base);
    assert_eq!(local(&f, CANDIDATE), base);
    assert_eq!(report["line_whole_at_read"], false);
    let made = report["created"].as_array().unwrap();
    assert!(made.iter().any(|v| v["store"] == "origin" && v["name"] == "candidate-3.3.x" && v["id"] == base));
    assert!(!made.iter().any(|v| v["store"] == "origin" && v["name"] == "develop-3.3.x"));
}

fn atomic(f: &Fixture, enabled: bool) {
    let dir = f.root.join("origin.git");
    raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "config", "receive.advertiseAtomic", if enabled { "true" } else { "false" }]);
}

fn pinned(f: &Fixture, a: &str, b: &str, policy: &str, exit: i32, outcome: &str) -> serde_json::Value {
    answer(command(f, &["add-release", "--version", "3.3", "--from", &format!("develop={a}"), "--from", &format!("candidate={b}"), "--policy-at", policy, "--actor", "test", "--json"]), "add-release", exit, outcome)
}

fn failed_plan() -> (Fixture, String, String, String) {
    let (f, policy) = ready();
    let a = local(&f, "refs/heads/develop");
    let b = child(&f, &a, "candidate pin");
    atomic(&f, false);
    pinned(&f, &a, &b, &policy, 5, "push-failed");
    (f, policy, a, b)
}

fn unfinished_pins_after_base_moves(selector: &[&str]) {
    let (f, policy, a, b) = failed_plan();
    let c = child(&f, &a, "new develop");
    raw(&f.git, &["update-ref", "refs/heads/develop", &c]);
    let mut words = vec!["add-release"];
    words.extend_from_slice(selector);
    words.extend_from_slice(&["--actor", "test", "--json"]);
    let refused = answer(command(&f, &words), "add-release", 3, "line-partly-open");
    let next = refused["next"].as_str().unwrap();
    for expected in [&a, &b, &policy] { assert!(next.contains(expected.as_str()), "{next}"); }
    assert!(!next.contains(c.as_str()));
    assert_eq!(remote_ref(&f, "origin", DEVELOP), "");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
    atomic(&f, true);
    pinned(&f, &a, &b, &policy, 0, "opened");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
    assert_eq!(local(&f, "refs/heads/develop"), c);
}

#[test]
fn unfinished_plan_bare_version_keeps_distinct_pins_after_base_moves() {
    unfinished_pins_after_base_moves(&["--version", "3.3"]);
}

#[test]
fn unfinished_plan_bare_feature_keeps_distinct_pins_after_base_moves() {
    unfinished_pins_after_base_moves(&["--feature"]);
}

#[test]
fn unfinished_plan_changed_policy_is_repeatedly_refused_then_old_policy_can_be_pinned() {
    let (f, old, a, b) = failed_plan();
    let new = crate::fixture::commit_policy(&f, &(crate::fixture::policy("\"origin\"") + "\n"));
    for _ in 0..2 {
        let refused = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 3, "policy-changed");
        let next = refused["next"].as_str().unwrap();
        assert!(next.contains(old.as_str()));
        assert!(next.contains(a.as_str()));
        assert!(next.contains(b.as_str()));
        assert!(!next.contains(new.as_str()));
    }
    atomic(&f, true);
    let result = pinned(&f, &a, &b, &old, 0, "opened");
    assert_eq!(result["policy_commit"], old);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
}

#[test]
fn explicit_new_policy_commit_consents_to_changed_policy() {
    let (f, old, a, b) = failed_plan();
    let new = crate::fixture::commit_policy(&f, &(crate::fixture::policy("\"origin\"") + "\n"));
    assert_ne!(new, old);
    atomic(&f, true);
    let result = pinned(&f, &a, &b, &new, 0, "opened");
    assert_eq!(result["policy_commit"], new);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
}

#[test]
fn unfinished_plan_keeps_pin_when_local_copy_moves_ahead() {
    let (f, policy, a, b) = failed_plan();
    let ahead = child(&f, &a, "local ahead");
    raw(&f.git, &["update-ref", DEVELOP, &ahead]);
    atomic(&f, true);
    pinned(&f, &a, &b, &policy, 0, "opened");
    assert_eq!(local(&f, DEVELOP), ahead);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
}

fn failed_second_remote_plan() -> (Fixture, String, String, String) {
    let (f, _) = ready();
    crate::fixture::remote(&f, "mirror");
    let policy = crate::fixture::commit_policy(&f, &crate::fixture::policy("\"origin\", \"mirror\""));
    let a = local(&f, "refs/heads/develop");
    let b = child(&f, &a, "candidate pin");
    let dir = f.root.join("mirror.git");
    raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "config", "receive.advertiseAtomic", "false"]);
    pinned(&f, &a, &b, &policy, 5, "push-failed");
    raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "config", "receive.advertiseAtomic", "true"]);
    (f, policy, a, b)
}

#[test]
fn descendant_on_line_record_is_copied_to_the_unfinished_remote() {
    let (f, policy, a, b) = failed_second_remote_plan();
    let moved = child(&f, &a, "record moved");
    put_remote(&f, "origin", DEVELOP, &moved);
    let report = pinned(&f, &a, &b, &policy, 0, "opened");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), moved);
    assert_eq!(remote_ref(&f, "mirror", DEVELOP), moved);
    assert_eq!(remote_ref(&f, "mirror", CANDIDATE), b);
    assert_eq!(local(&f, DEVELOP), a);
    assert_eq!(state(&report, "local", "develop-3.3.x"), "stale");
}

#[test]
fn rewritten_line_record_conflicts_before_the_next_remote_is_written() {
    let (f, policy, a, b) = failed_second_remote_plan();
    let rewritten = child(&f, f.base.as_str(), "unrelated record");
    raw(&f.git, &["push", "-q", "--force", "origin", &format!("{rewritten}:{DEVELOP}")]);
    pinned(&f, &a, &b, &policy, 3, "pin-conflict");
    assert_eq!(remote_ref(&f, "origin", DEVELOP), rewritten);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
    assert_eq!(remote_ref(&f, "mirror", DEVELOP), "");
    assert_eq!(remote_ref(&f, "mirror", CANDIDATE), "");
}

#[test]
fn unfinished_plan_accepts_behind_copy_but_does_not_move_it() {
    let (f, policy, a, b) = failed_plan();
    raw(&f.git, &["update-ref", DEVELOP, f.base.as_str()]);
    atomic(&f, true);
    let report = pinned(&f, &a, &b, &policy, 0, "opened");
    assert_eq!(state(&report, "local", "develop-3.3.x"), "stale");
    assert_eq!(local(&f, DEVELOP), f.base.as_str());
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
}

#[test]
fn unfinished_plan_refuses_divergent_copy_before_any_remote_write() {
    let (f, policy, a, b) = failed_plan();
    let divergent = child(&f, f.base.as_str(), "divergent copy");
    raw(&f.git, &["update-ref", DEVELOP, &divergent]);
    atomic(&f, true);
    pinned(&f, &a, &b, &policy, 3, "copy-conflict");
    assert_eq!(local(&f, DEVELOP), divergent);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), "");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
}

#[test]
fn already_open_finishes_plan_before_a_later_policy_change() {
    let (f, _, a, b) = failed_plan();
    put_remote(&f, "origin", DEVELOP, &a);
    put_remote(&f, "origin", CANDIDATE, &b);
    let result = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 0, "already-open");
    assert_eq!(result["created"].as_array().map_or(0, Vec::len), 0);
    let new = crate::fixture::commit_policy(&f, &(crate::fixture::policy("\"origin\"") + "\n"));
    let result = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 0, "already-open");
    assert_eq!(result["policy_commit"], new);
    assert_eq!(remote_ref(&f, "origin", DEVELOP), a);
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), b);
}

#[test]
fn no_plan_adopts_the_record_and_local_copy_in_pinned_next() {
    let (f, base) = ready();
    let local_id = child(&f, &base, "local candidate");
    put_remote(&f, "origin", DEVELOP, &base);
    raw(&f.git, &["update-ref", CANDIDATE, &local_id]);
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 3, "line-partly-open");
    let next = report["next"].as_str().unwrap();
    for word in [&base, &local_id] { assert!(next.contains(word.as_str()), "{next}"); }
    let text = report.to_string();
    assert!(text.contains(&format!("develop takes {base} from the line record: no plan for this line is logged in this clone")), "{text}");
    assert!(text.contains(&format!("candidate adopts {local_id} from the local copy: no plan for this line is logged in this clone")), "{text}");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
}

#[test]
fn no_plan_names_a_feature_role_with_no_copy_as_taken_from_base() {
    let (f, base) = ready();
    put_remote(&f, "origin", DEVELOP, &base);
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 3, "line-partly-open");
    let text = report.to_string();
    assert!(text.contains(&format!("candidate takes {base} from develop")), "{text}");
    assert!(!text.contains("new in this run"), "{text}");
    assert_eq!(remote_ref(&f, "origin", CANDIDATE), "");
    assert_eq!(local(&f, CANDIDATE), "");
}

#[test]
fn complete_record_fills_absent_local_copies_then_is_already_open() {
    let (f, base) = ready();
    put_remote(&f, "origin", DEVELOP, &base);
    put_remote(&f, "origin", CANDIDATE, &base);
    let first = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 0, "opened");
    assert_eq!(first["created"].as_array().unwrap().len(), 2);
    for branch in [DEVELOP, CANDIDATE] { assert_eq!(local(&f, branch), base); }
    let second = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 0, "already-open");
    assert_eq!(second["created"].as_array().map_or(0, Vec::len), 0);
    assert_eq!(second["next"], "ccwuji releases --actor test");
    for branch in [DEVELOP, CANDIDATE] { assert_eq!(remote_ref(&f, "origin", branch), base); }
}

#[test]
fn unfinished_plan_refuses_reordered_remotes_then_pinned_policy_finishes() {
    let (f, old, a, b) = failed_second_remote_plan();
    let new = crate::fixture::commit_policy(&f, &crate::fixture::policy("\"mirror\", \"origin\""));
    for _ in 0..2 {
        let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 3, "policy-changed");
        let next = report["next"].as_str().unwrap();
        assert!(next.contains(old.as_str()));
        assert!(next.contains(a.as_str()));
        assert!(next.contains(b.as_str()));
        assert!(!next.contains(new.as_str()));
        assert_eq!(remote_ref(&f, "mirror", DEVELOP), "");
        assert_eq!(remote_ref(&f, "mirror", CANDIDATE), "");
    }
    let result = pinned(&f, &a, &b, &old, 0, "opened");
    assert_eq!(result["policy_commit"], old);
    assert_eq!(remote_ref(&f, "mirror", DEVELOP), a);
    assert_eq!(remote_ref(&f, "mirror", CANDIDATE), b);
}

#[test]
fn moved_on_line_containing_pin_is_already_open_without_ref_writes() {
    let (f, base) = ready();
    let moved = child(&f, &base, "line advanced");
    for branch in [DEVELOP, CANDIDATE] {
        raw(&f.git, &["update-ref", branch, &moved]);
        put_remote(&f, "origin", branch, &moved);
    }
    let result = answer(command(&f, &["add-release", "--version", "3.3", "--from", &base, "--actor", "test", "--json"]), "add-release", 0, "already-open");
    assert_eq!(result["created"].as_array().map_or(0, Vec::len), 0);
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(local(&f, branch), moved);
        assert_eq!(remote_ref(&f, "origin", branch), moved);
    }
}
