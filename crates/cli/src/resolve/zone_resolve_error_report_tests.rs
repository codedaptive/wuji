// codechi:test rit
//! zone_resolve_error_report: one row per ZoneResolveError arm (and each kind of tree refusal), the exit, outcome,
//! owner and next SPEC-cli 03 ("In a zone folder") gives it, and for the wrapped arms what a request's resolve
//! answers for the error each wraps (03's resolve refusals, join's refusal report), and the line StateStale and
//! NotOurs carry. An Overlap names a conflicted path when its folder or inner path is one (join's rule), else none.
//! Unit tests: zone_resolve_error_report is pure.

use std::path::{Path, PathBuf};

use wuji_types::{
    GitError, GuardError, JoinError, JoinRunError, MarkedFile, Oid, OpPhase, OpRecord, OplogError,
    TreeWithPathsAnswerError, TreeWithPathsRefusal, ZoneResolveError,
};

use super::zone_resolve_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const COORDINATOR: Option<&str> = Some("the zone's coordinator");
const FIX: &str = "fix the files, then ccwuji resolve --actor <name>";
const REPEAT: &str = "repeat the same command";
const PUT_A_FILE: &str = "put a file at that path, then ccwuji resolve --actor <name>";
const FIX_THE_REASON: &str = "fix what the reason says, then ccwuji resolve --actor <name>";
const STATE: &str = "/g/worktrees/zone-b/wuji-zone-replay.json";

fn id(text: &str) -> Oid {
    Oid::parse(text).expect("an id")
}

fn record() -> OpRecord {
    OpRecord {
        op_id: "op-9".to_string(),
        key: "zone-resolve:b".to_string(),
        kind: "zone-replay".to_string(),
        actor: "coordinator".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase: OpPhase::Failed,
        moves: Vec::new(),
        result: None,
    }
}

/// A row: its name, the error, then the exit, outcome, owner and next expected, and the texts its lines must hold.
type Row = (&'static str, ZoneResolveError, ExitCode, &'static str, Option<&'static str>, String, Vec<&'static str>);

#[test]
fn zone_resolve_error_report_answers_each_arm_as_03_says() {
    let state = PathBuf::from(STATE);
    let conflicted = [PathBuf::from("src/z"), PathBuf::from("src/a/b")];
    let resolved = [PathBuf::from("src/m"), PathBuf::from("src/a/b")];
    let overlap = |folder: &str, inner: &str| TreeWithPathsRefusal::Overlap {
        folder: PathBuf::from(folder),
        inner: PathBuf::from(inner),
    };
    let tree = |error| ZoneResolveError::Tree(error);
    let refused = |refusal| tree(TreeWithPathsAnswerError::Refused(refusal));
    let rows: Vec<Row> = vec![
        ("git", ZoneResolveError::Git(GitError::refusal(vec!["x".to_string()], "fatal")), ExitCode::Failure, "failed",
            COORDINATOR, REPEAT.to_string(), vec![]),
        ("join, a commit that could not be signed",
            ZoneResolveError::Join(JoinError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"))),
            ExitCode::Failure, "signing-failed", Some("whoever holds the signing key"),
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \u{FDD3}".to_string(),
            vec!["output: fake signer: no key"]),
        ("join, a merge commit", ZoneResolveError::Join(JoinError::MergeCommit(id(A))), ExitCode::Refused, "refused",
            COORDINATOR,
            "rewrite the request's commits as one-parent commits with author dates, then ccwuji join".to_string(), vec![]),
        ("join, a pause on a partner's commit",
            ZoneResolveError::Join(JoinError::PausedOffLine { paused: id(A), tip: id(B) }), ExitCode::Refused, "refused",
            COORDINATOR,
            "put src/a/b, src/m, src/z back as bbbbbbbbbbbb has them (remove those it lacks), \
             remove /g/worktrees/zone-b/wuji-zone-replay.json by hand, then ccwuji after-publish --move b".to_string(),
            vec!["aaaaaaaaaaaa is a partner's commit a bridge merge keeps, so its resolution is not replayed"]),
        ("oplog", ZoneResolveError::Oplog(OplogError::Malformed { line: None, reason: "torn".to_string() }),
            ExitCode::Failure, "failed", COORDINATOR, REPEAT.to_string(), vec![]),
        ("op", ZoneResolveError::Op(record()), ExitCode::Failure, "failed", COORDINATOR, REPEAT.to_string(), vec![]),
        ("still marked",
            ZoneResolveError::StillMarked { files: vec![MarkedFile { path: PathBuf::from("src/file"), lines: vec![1] }] },
            ExitCode::Conflict, "still-marked", COORDINATOR, FIX.to_string(), vec![]),
        ("state stale", ZoneResolveError::StateStale {
                state: state.clone(), refname: "refs/heads/zone/b".to_string(), expected: Some(id(A)), actual: Some(id(B)),
            }, ExitCode::Refused, "refused", COORDINATOR,
            "remove /g/worktrees/zone-b/wuji-zone-replay.json by hand, then ccwuji after-publish --move b --actor <name>".to_string(),
            vec!["refs/heads/zone/b", A, B, STATE]),
        ("nothing to resolve", ZoneResolveError::NothingToResolve { state: state.clone() }, ExitCode::Done,
            "nothing-to-resolve", None, "ccwuji status".to_string(), vec![]),
        ("not ours", ZoneResolveError::NotOurs { path: state.clone(), reason: "it is not JSON".to_string() },
            ExitCode::Refused, "refused", COORDINATOR,
            "mend that file by hand, then ccwuji resolve --actor <name>; or remove it, then ccwuji after-publish --move b --actor <name>".to_string(),
            vec![STATE]),
        ("write", ZoneResolveError::Write(GuardError::BadConfig { path: state.clone(), why: "w".to_string() }),
            ExitCode::Failure, "failed", COORDINATOR, REPEAT.to_string(), vec![]),
        ("files, a folder", ZoneResolveError::Files(JoinRunError::ConflictedPathIsFolder { path: PathBuf::from("src") }),
            ExitCode::Refused, "refused", COORDINATOR, PUT_A_FILE.to_string(), vec![]),
        ("tree, a folder", refused(TreeWithPathsRefusal::FolderInFrom { path: PathBuf::from("src") }),
            ExitCode::Refused, "refused", COORDINATOR, PUT_A_FILE.to_string(), vec![]),
        ("tree, a path", refused(TreeWithPathsRefusal::NotAsStored { path: PathBuf::from("/abs") }),
            ExitCode::Refused, "refused", COORDINATOR, PUT_A_FILE.to_string(), vec![]),
        ("tree, overlap at a conflicted folder", refused(overlap("src/a/b", "src/a/b/c")), ExitCode::Refused, "refused",
            COORDINATOR, PUT_A_FILE.to_string(), vec!["conflicted path src/a/b was refused"]),
        ("tree, overlap at a conflicted inner path", refused(overlap("src/a", "src/a/b")), ExitCode::Refused, "refused",
            COORDINATOR, PUT_A_FILE.to_string(), vec!["conflicted path src/a/b was refused"]),
        ("tree, overlap at no conflicted path", refused(overlap("lib", "lib/x")), ExitCode::Refused, "refused",
            COORDINATOR, FIX_THE_REASON.to_string(), vec!["the conflicted paths were refused:"]),
        ("tree, unreadable", tree(TreeWithPathsAnswerError::Unreadable { message: "no tree id".to_string() }),
            ExitCode::Refused, "refused", COORDINATOR, FIX_THE_REASON.to_string(), vec![]),
        ("tree, git", tree(TreeWithPathsAnswerError::Git(GitError::refusal(Vec::new(), "fatal"))), ExitCode::Failure,
            "failed", COORDINATOR, REPEAT.to_string(), vec![]),
        ("unencodable", ZoneResolveError::Unencodable { path: PathBuf::from("src/x") }, ExitCode::Failure, "failed",
            COORDINATOR, REPEAT.to_string(), vec![]),
    ];
    for (name, error, exit, outcome, owner, next, held) in rows {
        let report = zone_resolve_error_report(error, "b", &conflicted, &resolved, Path::new(STATE), None);
        assert_eq!(report.verb, "resolve", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.owner.as_deref(), owner, "{name}");
        assert_eq!(report.next, next, "{name}");
        let fresh_replay = report.fields.iter().find(|(field, _)| field == "fresh_replay").map(|(_, value)| value);
        let expected = (name == "join, a pause on a partner's commit").then(|| {
            OutValue::Object(vec![
                ("tip".to_string(), OutValue::Text(B.to_string())),
                ("files".to_string(), OutValue::Texts(["src/a/b", "src/m", "src/z"].map(str::to_string).to_vec())),
                ("state".to_string(), OutValue::Text(STATE.to_string())),
            ])
        });
        assert_eq!(fresh_replay, expected.as_ref(), "{name}");
        let lines = report.lines.join("\n");
        for text in held {
            assert!(lines.contains(text), "{name}: {text} not in {lines}");
        }
    }
}

#[test]
fn a_zone_with_a_space_is_one_shell_word_in_the_after_publish_next() {
    let state = PathBuf::from("/g/a b/wuji-zone-replay.json");
    let stale = ZoneResolveError::StateStale { state: state.clone(), refname: "r".to_string(), expected: None, actual: None };
    let not_ours = ZoneResolveError::NotOurs { path: state, reason: "it is not JSON".to_string() };
    for (name, error, expected) in [
        ("state stale", stale,
            "remove /g/a b/wuji-zone-replay.json by hand, then ccwuji after-publish --move 'my zone' --actor <name>"),
        ("not ours", not_ours,
            "mend that file by hand, then ccwuji resolve --actor <name>; or remove it, then ccwuji after-publish --move \
             'my zone' --actor <name>"),
    ] {
        let next = zone_resolve_error_report(error, "my zone", &[], &[], Path::new("/g/a b/wuji-zone-replay.json"), None).next;
        assert_eq!(fill_next_words(&next, |word| shell_word_for(word, false)), expected, "{name}");
    }
}
