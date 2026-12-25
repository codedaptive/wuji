// codechi:test rit
//! run_guard_hook: hook input that is not UTF-8 is refused (exit 3) by run_guard_hook's read of its input, before
//! land::guard_decide_with_packs, with no ref moved. With WUJI_OP set and the op log unreadable (its path a
//! directory), a reference-transaction committed or aborted is let through (exit 0, nothing printed) without reading
//! the op log, and a prepared one, guarded line or not, fails on the op log (exit 5), with no ref moved.
//! Each test runs the ccwuji binary with the hook's words and input, as git would, in a
//! throwaway repository whose guard land::guard_install_chained put in; the cli lane owns it.
//! The installed-hook and marked-op cases are in guard.rs.

use std::fs;

use crate::guard_fixture::Guard;
use crate::json::check;
use wuji_api::GitRepo;

#[test]
fn guard_hotfix_evidence_allows_origin_move() {
    let mut g = Guard::new();
    check(g.ccwuji(&["--actor", "test", "--json", "evidence", "add", "security", g.new.as_str()]),
        "evidence", 0, "recorded");
    crate::support::write_fixture_rule(g.f.git.repo(), &g.f.init_args, &["--require-publish", "tests"]).unwrap();
    let path = g.f.common.join("wuji/config.json");
    let mut config = fs::read_to_string(&path).unwrap();
    let start = config.find("\"evidence\":{").unwrap();
    let end = start + config[start..].find('}').unwrap() + 1;
    config.replace_range(start..end, "\"evidence\":{\"land\":[],\"publish\":[\"tests\"],\"hotfix\":[\"security\"]}");
    fs::write(path, config).unwrap();
    let op = wuji_types::Op {
        op_id: "hotfix-guard-test".into(), key: "hotfix-guard-test".into(), kind: "publish-hotfix".into(),
        actor: "test".into(), reason: "hotfix".into(), at: 1_700_000_000,
        moves: vec![wuji_types::RefMove { refname: "refs/heads/main".into(), old: Some(g.f.base.clone()), new: g.new.clone() }],
    };
    crate::support::with_store(&g.f.common, |store| oplog::append_op_record_in(store, &oplog::intent_record(&op))).unwrap();
    g.env.push((wuji_types::WUJI_OP_ENV.into(), "hotfix-guard-test".into()));
    let output = g.hook(&["--json", "guard-hook", "reference-transaction", "prepared"], &line(&g, "refs/heads/main"));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn guard_invalid_utf8_input_refuses_without_moving_any_ref() {
    let g = Guard::new(); let before = g.branches();
    let report = check(g.hook(&["--json", "guard-hook", "reference-transaction", "prepared"], b"\xff"),
        "guard-hook", 3, "refused");
    assert!(report.lines().contains("the guard cannot read the hook's input"));
    assert!(report.lines().contains("it is not UTF-8")); assert_eq!(report.text("owner"), "the harness that installs the guard");
    assert_eq!(g.branches(), before);
}

/// A Guard whose WUJI_OP names an op and whose op log path is a directory, so any read of the op log fails.
fn unreadable_log() -> Guard {
    let mut g = Guard::new();
    g.env.push((wuji_types::WUJI_OP_ENV.into(), "op-guard-zit".into()));
    let log = oplog_files::oplog_path(&g.f.common);
    if log.exists() { fs::remove_file(&log).unwrap(); }
    fs::create_dir_all(&log).unwrap();
    g
}

fn line(g: &Guard, refname: &str) -> Vec<u8> { format!("{} {} {refname}\n", g.f.base, g.new).into_bytes() }

fn let_through_unread(state: &str) {
    let g = unreadable_log(); let before = g.branches();
    let output = g.hook(&["--json", "guard-hook", "reference-transaction", state], &line(&g, "refs/heads/integration"));
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}"); assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(g.branches(), before);
}

fn prepared_reads_the_log(refname: &str) {
    let g = unreadable_log(); let before = g.branches();
    let report = check(g.hook(&["--json", "guard-hook", "reference-transaction", "prepared"], &line(&g, refname)),
        "guard-hook", 5, "failed");
    let tail = oplog_files::oplog_path(std::path::Path::new(""));
    assert!(report.lines().contains(tail.to_str().unwrap()), "{}", report.lines());
    assert_eq!(g.branches(), before);
}

#[test]
fn guard_committed_lets_through_without_reading_the_op_log() { let_through_unread("committed"); }

#[test]
fn guard_aborted_lets_through_without_reading_the_op_log() { let_through_unread("aborted"); }

#[test]
fn guard_prepared_guarded_line_fails_on_an_unreadable_op_log() { prepared_reads_the_log("refs/heads/integration"); }

#[test]
fn guard_prepared_unguarded_line_fails_on_an_unreadable_op_log() { prepared_reads_the_log("refs/heads/feature"); }
