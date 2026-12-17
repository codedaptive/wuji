//! request_run_for: a request folder gives its ref, its zone's join lock, the snapshot target and the derived op key;
//! an attempt folder is the attempt-folder refusal for join and for resolve; an argument is resolve's usage and
//! passes for join, whose words run_join reads.
//! Unit tests: join/attempt_refusal, args/usage_report and opkey's op_key are used directly; the request
//! folder case runs folders::plan::request_branch, exported and pure on data. Git::new runs nothing.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use folders::{FolderKind, FolderRecord};
use gitio::Oid;
use oplog::LockName;
use snapshot::SnapshotTarget;

use super::request_run_for;
use crate::args::{find_verb, ParsedArgs};
use crate::config::Config;
use crate::context::FolderContext;
use crate::report::{ExitCode, Report};
use crate::shell::ShellContext;

/// A join line in a request or attempt folder of zone core, request fix-1; join_names_tests uses it too.
pub(super) fn context(kind: FolderKind, rest: Vec<String>) -> ShellContext {
    let record = FolderRecord {
        kind,
        zone: "core".to_string(),
        request: Some("fix-1".to_string()),
        base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: Some("zone/core".to_string()),
    };
    let config = Config {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
        zones: BTreeMap::new(),
        root_files: Vec::new(),
        build_dirs: Vec::new(),
        cap_bytes: 5_242_880,
        floor_bytes: 0,
        formatter: None,
        evidence: None,
        hotfix: None,
        save_refuse: None,
        receipts: None,
        moot: None,
        join_wait_seconds: None,
        merge: Default::default(),
    };
    ShellContext {
        args: ParsedArgs {
            verb: find_verb("join").expect("join is a verb"),
            rest,
            dash_dash: None,
            json: false,
            key: None,
            actor: None,
        },
        actor: "core/fix-1".to_string(),
        folder: Some(FolderContext {
            toplevel: PathBuf::from("/w/fix-1"),
            git_dir: PathBuf::from("/r/.git/worktrees/fix-1"),
            common: PathBuf::from("/r/.git"),
            record,
        }),
        config: Some(config),
        protected: Vec::new(),
        folders_wait: Duration::ZERO,
    }
}

fn attempt_refused(verb: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("this is attempt folder 3 of request fix-1: ccwuji {verb} runs in the request's own folder"),
            "nothing ran".to_string(),
        ],
        owner: Some("this request".to_string()),
        next: "keep or drop the attempts, then ccwuji join in the request's folder".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn join_in_an_attempt_folder_is_refused() {
    let context = context(FolderKind::Attempt(3), Vec::new());
    assert_eq!(request_run_for(&context, "join").unwrap_err(), attempt_refused("join"));
}

#[test]
fn resolve_in_an_attempt_folder_is_refused() {
    let context = context(FolderKind::Attempt(3), Vec::new());
    assert_eq!(request_run_for(&context, "resolve").unwrap_err(), attempt_refused("resolve"));
}

/// resolve refuses any word with its usage; join's words are run_join's to read (join_names), so they pass here.
#[test]
fn an_argument_is_resolves_usage_and_joins_to_read() {
    for words in [&["now"][..], &["--with", "web"]] {
        let context = context(FolderKind::Request, words.iter().map(ToString::to_string).collect());
        let report = request_run_for(&context, "resolve").unwrap_err();
        assert_eq!(report.exit, ExitCode::Usage, "{words:?}");
        assert_eq!(report.verb, "resolve");
        assert_eq!(report.lines[0], "resolve takes no arguments");
        assert_eq!(report.next, "ccwuji resolve ([--key <operation key>] [--json] | --actor <name> [--key <operation key>] [--json])");
        let run = request_run_for(&context, "join").expect("join's words are run_join's");
        assert_eq!(run.request_ref, "refs/heads/req/core/fix-1", "{words:?}");
    }
}

#[test]
fn a_request_folder_gives_its_ref_lock_target_and_key() {
    let context = context(FolderKind::Request, Vec::new());
    let run = request_run_for(&context, "join").expect("a request folder runs");
    assert_eq!(run.request_ref, "refs/heads/req/core/fix-1");
    assert_eq!(run.lock, LockName::Join("core".to_string()));
    assert_eq!(run.key, "join-ae50f85dfaa45ab9");
    assert_eq!(
        run.target,
        SnapshotTarget {
            zone: "core".to_string(),
            request: "fix-1".to_string(),
            attempt: None,
            actor: "core/fix-1".to_string(),
        }
    );
    assert_eq!(run.git.repo, PathBuf::from("/w/fix-1"));
}
