//! squash_part_refusal_report: each answer that moved nothing, for --fix and --without, with its exit, outcome,
//! lines, owner, next and fields; a squash's answer is a failure.

use std::path::PathBuf;

use gitio::Oid;
use land::{SquashAnswer, SquashPart, SquashPartAnswer};
use oplog::ChangeId;

use super::squash_part_refusal_report;
use crate::report::{ExitCode, OutValue, Report};

const C1: &str = "1111111111111111111111111111111111111111";
const C2: &str = "2222222222222222222222222222222222222222";
const CHANGE: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";
const WHOLE: &str = "ccwuji squash a --actor <name>";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn refused(line: &str, owner: &str, next: &str) -> Report {
    report(ExitCode::Refused, "refused", &[line, "nothing was moved"], Some(owner), next)
}

fn conflict(carries: &str, request: OutValue, next: &str) -> Report {
    let first = format!(
        "replaying commit 1111111111111111111111111111111111111111 ({carries}) in zone a's new order conflicts in:"
    );
    Report {
        fields: vec![
            ("zone".to_string(), OutValue::Text("a".to_string())),
            ("commit".to_string(), OutValue::Text(C1.to_string())),
            ("request".to_string(), request),
            ("files".to_string(), OutValue::Texts(vec!["src/a/x".to_string(), "src/a/y".to_string()])),
            ("zone_move".to_string(), OutValue::Null),
        ],
        ..report(ExitCode::Conflict, "conflict", &[&first, "src/a/x", "src/a/y", "nothing was moved"],
            Some("zone a"), next)
    }
}

#[test]
fn squash_part_refusal_report_words_each_answer_that_moved_nothing() {
    let fix = SquashPart::Fix { request: "r3".to_string() };
    let without = SquashPart::Without { requests: vec!["r2".to_string(), "r4".to_string()] };
    let conflicted = |request: Option<&str>| SquashPartAnswer::ReorderConflicted {
        commit: oid(C1),
        request: request.map(str::to_string),
        files: vec![PathBuf::from("src/a/x"), PathBuf::from("src/a/y")],
    };
    let r5 = || OutValue::Text("r5".to_string());

    for (name, part, answer, expected) in [
        ("fix not joined", &fix, SquashPartAnswer::NotJoined { request: "r3".to_string() }, refused(
            "no commit of zone a carries request r3: the fix has not joined the zone",
            "request r3",
            "ccwuji join in request r3's folder, then repeat the same command",
        )),
        ("without not joined", &without, SquashPartAnswer::NotJoined { request: "r4".to_string() }, refused(
            "no commit of zone a carries request r4, so it cannot be held back",
            "the --without names",
            "name a request joined to zone a since origin, then repeat the same command",
        )),
        ("no squash out", &fix, SquashPartAnswer::NoSquashOut, refused(
            "zone a has no squash out to fold the fix into: none, or the one there is published",
            "the squash ref",
            WHOLE,
        )),
        ("landing", &fix, SquashPartAnswer::Landing { commit: oid(C1), change_id: ChangeId::parse(CHANGE).unwrap() },
            refused(
                "squash 1111111111111111111111111111111111111111 of zone a is the landing in flight (change \
                 kkkkllllmmmmnnnnooooppppqqqqrrrr), so it cannot be squashed again",
                "the landing in flight",
                "ccwuji publish --actor <name> or ccwuji back-out --actor <name>, then repeat the same command",
            )),
        ("source not in zone", &fix, SquashPartAnswer::SourceNotInZone { squash_of: oid(C2) }, refused(
            "zone a holds neither commit 2222222222222222222222222222222222222222, the squash's source, nor its replay",
            "the zone branch",
            WHOLE,
        )),
        ("merge in zone", &without, SquashPartAnswer::MergeInZone { commit: oid(C1) }, refused(
            "zone a holds merge commit 1111111111111111111111111111111111111111, which cannot be moved as one change",
            "the zone branch",
            WHOLE,
        )),
        ("reorder mismatch", &fix, SquashPartAnswer::ReorderMismatch { expected: oid(C1), found: oid(C2) }, refused(
            "zone a's new order ends on tree 2222222222222222222222222222222222222222, not the old tip's tree \
             1111111111111111111111111111111111111111",
            "the zone branch",
            WHOLE,
        )),
        ("fix conflicted", &fix, conflicted(Some("r5")), conflict("request r5", r5(), WHOLE)),
        ("without conflicted", &without, conflicted(Some("r5")),
            conflict("request r5", r5(), "ccwuji squash a --without r2 --without r4 --without r5 --actor <name>")),
        ("without conflicted, no request", &without, conflicted(None),
            conflict("which carries no request", OutValue::Null, WHOLE)),
        ("squashed", &fix, SquashPartAnswer::Squashed(SquashAnswer::Nothing { source: oid(C1) }), report(
            ExitCode::Failure, "failed", &["a squash's answer, not a refusal, reached the refusal report"], None,
            "repeat the same command",
        )),
    ] {
        assert_eq!(squash_part_refusal_report("a", part, &answer), expected, "{name}");
    }
}
