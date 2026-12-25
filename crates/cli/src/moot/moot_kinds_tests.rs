// codechi:test rit
//! moot_kinds: each event the spec lists, routine answers giving none, and several kinds at once in order.

use wuji_types::{OpPhase, OpRecord};

use super::{moot_kinds, MootKind};
use crate::report::{ExitCode, OutValue, Report};

fn report(verb: &str, exit: ExitCode, outcome: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: vec!["first".to_string()],
        owner: None,
        next: "ccwuji status".to_string(),
        fields: Vec::new(),
    }
}

fn with_field(mut report: Report, name: &str, value: OutValue) -> Report {
    report.fields.push((name.to_string(), value));
    report
}

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(items.iter().map(|item| item.to_string()).collect())
}

fn pause(zone: &str, folder: &str) -> OutValue {
    let text = |value: &str| OutValue::Text(value.to_string());
    OutValue::Object(vec![
        ("zone".to_string(), text(zone)),
        ("folder".to_string(), text(folder)),
        ("commit".to_string(), text("c0ffee")),
    ])
}

/// after-publish whose `paused` lists zones a and b; zone a's found-paused line is among the lines, and zone b's too
/// when `b_found`.
fn after_publish(b_found: bool) -> Report {
    let mut answer = with_field(
        report("after-publish", ExitCode::Done, "moved"),
        "paused",
        OutValue::List(vec![pause("a", "/r/a"), pause("b", "/r/b")]),
    );
    answer.lines.push("zone a is paused in /r/a: ccwuji resolve there first".to_string());
    if b_found {
        answer.lines.push("zone b is paused in /r/b: ccwuji resolve there first".to_string());
    }
    answer
}

fn op(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-1".to_string(),
        key: "k".to_string(),
        kind: "land".to_string(),
        actor: "a".to_string(),
        reason: String::new(),
        at: 0,
        phase,
        moves: Vec::new(),
        result: None,
    }
}

#[test]
fn each_event_and_routine_answers() {
    use MootKind::*;
    let rows: Vec<(&str, Report, Vec<OpRecord>, Vec<MootKind>)> = vec![
        ("join conflicted", report("join", ExitCode::Conflict, "conflicted"), vec![], vec![Conflict]),
        ("resolve files-written", report("resolve", ExitCode::Conflict, "files-written"), vec![], vec![Conflict]),
        ("after-publish paused b", after_publish(false), vec![], vec![Pause]),
        ("resolve rebased", report("resolve", ExitCode::Done, "rebased"), vec![], vec![Resolved]),
        ("zone resolve moved", report("resolve", ExitCode::Done, "moved"), vec![], vec![Resolved]),
        ("overlap overlaps", report("overlap", ExitCode::Done, "overlaps"), vec![], vec![Collision]),
        ("status after a Done recover", report("status", ExitCode::Done, "joined"), vec![op(OpPhase::Done)], vec![Recovery]),
        ("save after a Failed recover", report("save", ExitCode::Done, "written"), vec![op(OpPhase::Failed)], vec![Recovery]),
        ("undo undone", report("undo", ExitCode::Done, "undone"), vec![], vec![Undo]),
        (
            "restore restored with moves",
            with_field(report("restore", ExitCode::Done, "restored"), "moves", texts(&["refs/heads/x: a -> b"])),
            vec![],
            vec![Undo],
        ),
        ("land refused", report("land", ExitCode::Refused, "refused"), vec![], vec![Refusal]),
        ("guard-hook refused", report("guard-hook", ExitCode::Refused, "refused"), vec![], vec![Refusal]),
        ("join usage", report("join", ExitCode::Usage, "usage"), vec![], vec![Refusal]),
        ("status done", report("status", ExitCode::Done, "saved"), vec![], vec![]),
        ("save written", report("save", ExitCode::Done, "written"), vec![], vec![]),
        ("join joined", report("join", ExitCode::Done, "joined"), vec![], vec![]),
        ("overlap no-overlap", report("overlap", ExitCode::Done, "no-overlap"), vec![], vec![]),
        ("land landed", report("land", ExitCode::Done, "landed"), vec![], vec![]),
        (
            "restore restored with no moves",
            with_field(report("restore", ExitCode::Done, "restored"), "moves", texts(&[])),
            vec![],
            vec![],
        ),
        ("after-publish with only found pauses", after_publish(true), vec![], vec![]),
        ("land usage", report("land", ExitCode::Usage, "usage"), vec![], vec![]),
        ("resolve nothing-to-resolve", report("resolve", ExitCode::Done, "nothing-to-resolve"), vec![], vec![]),
        ("an Intent left by recover", report("save", ExitCode::Done, "written"), vec![op(OpPhase::Intent)], vec![]),
        (
            "join refused after a recover",
            report("join", ExitCode::Refused, "refused"),
            vec![op(OpPhase::Intent), op(OpPhase::Done), op(OpPhase::Failed)],
            vec![Recovery, Refusal],
        ),
        (
            "resolve conflicted again after a recover",
            report("resolve", ExitCode::Conflict, "conflicted"),
            vec![op(OpPhase::Done)],
            vec![Conflict, Recovery],
        ),
    ];
    for (name, answer, recovered, expected) in rows {
        assert_eq!(moot_kinds(&answer, &recovered), expected, "{name}");
    }
}
