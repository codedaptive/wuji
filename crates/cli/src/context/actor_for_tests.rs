// codechi:test rit
//! actor_for: a hook verb with no --actor acts as "git" and refuses --actor; a read-only verb acts as nobody with or
//! without --actor; a setup verb acts as nobody and refuses --actor; agent verbs act as "<zone>/<request>" and
//! refuse --actor; harness verbs require --actor; in a zone folder status acts as nobody and refuses --actor, and
//! resolve requires --actor, while other agent verbs are refused there. Only agent verbs read the folder record:
//! the other kinds are given a reader that panics.
//! Unit tests: besides actor_for it uses the args verb types and the folder record, which are plain data, and
//! args/usage_report and the verb table, which are pure.

use folders::{FolderKind, FolderRecord};
use gitio::Oid;

use super::actor_for;
use crate::args::{LockNeed, VerbKind, VerbSpec, VERBS};
use crate::report::{ExitCode, Report};

fn unread() -> Result<&'static FolderRecord, Report> {
    panic!("only agent verbs read the folder")
}

const HOOK: VerbSpec = VerbSpec {
    name: "guard-hook",
    kind: VerbKind::Hook,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji guard-hook <hook>",
};

#[test]
fn a_hook_verb_acts_as_git() {
    assert_eq!(actor_for(&HOOK, None, unread), Ok("git".to_string()));
}

const READ_ONLY: VerbSpec = VerbSpec {
    name: "log",
    kind: VerbKind::ReadOnly,
    lock: LockNeed::NoLock,
    needs_config: true,
    usage: "ccwuji log [--actor <name>]",
};

#[test]
fn a_read_only_verb_acts_as_nobody_with_and_without_actor() {
    assert_eq!(actor_for(&READ_ONLY, None, unread), Ok(String::new()));
    assert_eq!(actor_for(&READ_ONLY, Some("agent-a"), unread), Ok(String::new()));
}

const AGENT: VerbSpec = VerbSpec {
    name: "save",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji save [--json]",
};

fn verb(name: &str) -> &'static VerbSpec {
    VERBS.iter().find(|verb| verb.name == name).expect("the verb is in the table")
}

fn init() -> &'static VerbSpec {
    verb("init")
}

fn record(request: Option<&str>) -> FolderRecord {
    FolderRecord {
        kind: if request.is_some() { FolderKind::Request } else { FolderKind::Zone },
        zone: "a".to_string(),
        request: request.map(str::to_string),
        base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
        work_order_paths: Vec::new(),
        needed_paths: Vec::new(),
        parent: request.map(|_| "zone/a".to_string()),
    }
}

#[test]
fn an_agent_verb_acts_as_its_request() {
    let request = record(Some("r1"));
    assert_eq!(actor_for(&AGENT, None, || Ok(&request)), Ok("a/r1".to_string()));
}

#[test]
fn an_agent_verb_refuses_actor_as_usage() {
    let request = record(Some("r1"));
    let report = actor_for(&AGENT, Some("agent-a"), || Ok(&request)).expect_err("usage");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.verb, "save");
    assert_eq!(report.lines[0], "agent verbs take the actor from the folder record");
    assert_eq!(report.next, "ccwuji save [--json]");
}

#[test]
fn an_agent_verb_outside_a_request_folder_is_refused_naming_the_folder() {
    let zone = record(None);
    let report = actor_for(&AGENT, None, || Ok(&zone)).expect_err("refused");
    assert_eq!(report.exit as i32, 3);
    assert_eq!(report.verb, "save");
    let why = "this is a zone folder (zone a): agent verbs run in a request folder";
    assert_eq!(report.lines, vec![why.to_string(), "nothing ran".to_string()]);
    assert_eq!(report.next, "run ccwuji save inside a request folder Wuji made");
}

/// A verb's name, its folder's record, its --actor, and the actor it acts as or its usage reason and next step (None:
/// the verb table's usage line).
type ZoneRow<'a> = (&'a str, &'a FolderRecord, Option<&'a str>, Result<&'a str, (&'a str, Option<&'a str>)>);

#[test]
fn status_and_resolve_run_in_a_zone_folder() {
    let (zone, request) = (record(None), record(Some("r1")));
    let resolve_usage = Err((
        "--actor <name> is required to resolve in a zone folder",
        Some("ccwuji resolve --actor <name> [--key <operation key>] [--json]"),
    ));
    let agent_usage = Err(("agent verbs take the actor from the folder record", None));
    let cases: [ZoneRow; 8] = [
        ("status", &zone, None, Ok("")),
        ("status", &zone, Some("coord"), agent_usage),
        ("resolve", &zone, Some("coord"), Ok("coord")),
        ("resolve", &zone, None, resolve_usage),
        ("resolve", &zone, Some(""), resolve_usage),
        ("save", &zone, Some("coord"), agent_usage),
        ("status", &request, Some("coord"), agent_usage),
        ("resolve", &request, None, Ok("a/r1")),
    ];
    for (name, folder, flag, expected) in cases {
        let row = format!("{name} in {:?} with {flag:?}", folder.kind);
        match (actor_for(verb(name), flag, || Ok(folder)), expected) {
            (Ok(actor), Ok(want)) => assert_eq!(actor, want, "{row}"),
            (Err(report), Err((why, next))) => {
                assert_eq!(report.exit, ExitCode::Usage, "{row}");
                assert_eq!(report.lines[0], why, "{row}");
                assert_eq!(report.next, next.unwrap_or(verb(name).usage), "{row}");
            }
            (answer, _) => panic!("{row}: {answer:?}"),
        }
    }
}

#[test]
fn a_harness_verb_acts_as_actor() {
    assert_eq!(actor_for(init(), Some("harness-1"), unread), Ok("harness-1".to_string()));
}

#[test]
fn a_harness_verb_without_actor_is_usage() {
    let report = actor_for(init(), None, unread).expect_err("usage");
    assert_eq!(report.exit as i32, 2);
    assert_eq!(report.verb, "init");
    let verbs = "verbs: absorb, after-publish, back-out, backup, bisect, commit-files, disk, evidence, folder, guard, \
                 guard-hook, help, init, install, join, land, log, need, overlap, publish, publish-hotfix, rereview, \
                 resolve, restore, restore-backup, save, snapshot, squash, stats, status, sweep, undo, uninit, uninstall, \
                 withdraw, would-merge";
    assert_eq!(report.lines, vec!["--actor <name> is required".to_string(), verbs.to_string()]);
    assert_eq!(report.next, init().usage);
}

#[test]
fn a_harness_verb_with_an_empty_actor_is_usage() {
    assert_eq!(actor_for(init(), Some(""), unread).expect_err("usage").exit, ExitCode::Usage);
}

#[test]
fn a_hook_verb_refuses_actor_as_usage() {
    let report = actor_for(&HOOK, Some("agent-a"), unread).expect_err("usage");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.verb, "guard-hook");
    assert_eq!(report.lines[0], "hook verbs are run by git and take no --actor");
    assert_eq!(report.next, "ccwuji guard-hook <hook>");
}

const SETUP: VerbSpec = VerbSpec {
    name: "install",
    kind: VerbKind::Setup,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji install [--json]",
};

#[test]
fn a_setup_verb_acts_as_nobody() {
    assert_eq!(actor_for(&SETUP, None, unread), Ok(String::new()));
}

#[test]
fn a_setup_verb_refuses_actor_as_usage() {
    let report = actor_for(&SETUP, Some("agent-a"), unread).expect_err("usage");
    assert_eq!(report.exit, ExitCode::Usage);
    assert_eq!(report.verb, "install");
    assert_eq!(report.lines[0], "install and uninstall take no --actor");
    assert_eq!(report.next, "ccwuji install [--json]");
}
