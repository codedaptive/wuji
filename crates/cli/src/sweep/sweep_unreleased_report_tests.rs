// codechi:test rit
//! sweep_unreleased_report: the refs swept and the build report, the set-aside fields empty lists, then the release
//! failure's lines and fields, with its exit, outcome, owner and next; ", then ccwuji sweep" follows that next unless
//! it already repeats sweep ("repeat the same command..." or naming "ccwuji sweep").

use std::path::PathBuf;

use wuji_types::{SweepBuildOutcome, SweptRefs};

use super::sweep_unreleased_report;
use verbs::report::{ExitCode, OutValue, Report};

const DELETED: [&str; 2] = ["refs/wuji/replayed/gone/abc", "refs/t3/old"];

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(items.iter().map(ToString::to_string).collect())
}

fn swept(deleted: &[&str]) -> SweptRefs {
    SweptRefs {
        deleted: deleted.iter().map(ToString::to_string).collect(),
        gone: Vec::new(),
        unreachable: Vec::new(),
        held: Vec::new(),
    }
}

/// A release failure: exit, outcome, owner, one line, next and fields as given.
fn release(exit: ExitCode, outcome: &str, owner: Option<&str>, next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "sweep".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: vec!["could not release the folders lock".to_string()],
        owner: owner.map(ToString::to_string),
        next: next.to_string(),
        fields,
    }
}

/// The report expected: sweep's fields deleted, gone, unreachable, held, removed, freed_bytes, then set_aside and
/// set_aside_left empty lists, then `extra`.
#[allow(clippy::too_many_arguments)]
fn expected(
    exit: ExitCode,
    outcome: &str,
    owner: Option<&str>,
    lines: &[&str],
    next: &str,
    deleted: &[&str],
    removed: &[&str],
    freed: OutValue,
    extra: Vec<(String, OutValue)>,
) -> Report {
    let mut fields = vec![
        ("deleted".to_string(), texts(deleted)),
        ("gone".to_string(), texts(&[])),
        ("unreachable".to_string(), OutValue::List(vec![])),
        ("held".to_string(), OutValue::List(vec![])),
        ("removed".to_string(), texts(removed)),
        ("freed_bytes".to_string(), freed),
        ("set_aside".to_string(), OutValue::Texts(vec![])),
        ("set_aside_left".to_string(), OutValue::List(vec![])),
    ];
    fields.extend(extra);
    Report {
        verb: "sweep".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: owner.map(ToString::to_string),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn sweep_unreleased_report_cases() {
    let build = SweepBuildOutcome { removed: vec![PathBuf::from("/w/fix-1/target")], freed_bytes: 2048 };
    let swept_lines = [
        "deleted refs/wuji/replayed/gone/abc",
        "deleted refs/t3/old",
        "removed build dir /w/fix-1/target",
        "freed 2048 bytes of build dirs",
        "could not release the folders lock",
    ];
    let holder = || vec![("holder".to_string(), OutValue::Text("pid 42".to_string()))];
    let rows: Vec<(&str, SweptRefs, Option<&SweepBuildOutcome>, Report, Report)> = vec![
        (
            "a next that repeats the same command already repeats sweep",
            swept(&DELETED),
            Some(&build),
            release(ExitCode::Failure, "failed", None, "repeat the same command", Vec::new()),
            expected(
                ExitCode::Failure,
                "failed",
                None,
                &swept_lines,
                "repeat the same command",
                &DELETED,
                &["/w/fix-1/target"],
                OutValue::Number(2048),
                Vec::new(),
            ),
        ),
        (
            "a next naming ccwuji sweep is kept, and the release's owner and fields are carried",
            swept(&DELETED),
            Some(&build),
            release(ExitCode::Busy, "busy", Some("pid 42"), "wait for pid 42, then ccwuji sweep", holder()),
            expected(
                ExitCode::Busy,
                "busy",
                Some("pid 42"),
                &swept_lines,
                "wait for pid 42, then ccwuji sweep",
                &DELETED,
                &["/w/fix-1/target"],
                OutValue::Number(2048),
                holder(),
            ),
        ),
        (
            "a next that does not repeat sweep is followed by ccwuji sweep",
            swept(&DELETED),
            Some(&build),
            release(ExitCode::Failure, "failed", None, "remove the stale lock file", Vec::new()),
            expected(
                ExitCode::Failure,
                "failed",
                None,
                &swept_lines,
                "remove the stale lock file, then ccwuji sweep",
                &DELETED,
                &["/w/fix-1/target"],
                OutValue::Number(2048),
                Vec::new(),
            ),
        ),
        (
            "nothing deleted and no idle days keeps sweep's nothing-to-sweep and build lines",
            swept(&[]),
            None,
            release(ExitCode::Busy, "busy", None, "repeat the same command later", Vec::new()),
            expected(
                ExitCode::Busy,
                "busy",
                None,
                &[
                    "nothing to sweep",
                    "build dirs not swept: no --idle-days",
                    "could not release the folders lock",
                ],
                "repeat the same command later",
                &[],
                &[],
                OutValue::Null,
                Vec::new(),
            ),
        ),
    ];
    for (case, swept, build, release, expected) in rows {
        assert_eq!(sweep_unreleased_report(&swept, build, release), expected, "{case}");
    }
}
