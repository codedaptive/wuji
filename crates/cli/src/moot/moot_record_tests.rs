// codechi:test zit
//! moot_record: the whole record against a hand-written line, nulls, a 51-path answer's two members, and a next
//! with marked words written as --json writes it.

use std::path::PathBuf;

use super::{moot_record, MootFacts, MootKind, RecordParts};
use crate::report::render_json;
use verbs::report::{next_word, ExitCode, Report};

fn parts() -> RecordParts {
    RecordParts {
        version: "0.4.2".to_string(),
        time: "2026-12-10T09:30:00Z".to_string(),
        kinds: vec![MootKind::Conflict, MootKind::Recovery],
        facts: MootFacts {
            repo: Some(PathBuf::from("/r/.git")),
            folder: Some(PathBuf::from("/r/req")),
            zone: Some("core".to_string()),
            request: Some("fix-1".to_string()),
            actor: "agent-7".to_string(),
            config_moot: Some(true),
        },
        paths: vec!["src/a.rs".to_string(), "src/\"b\".rs".to_string()],
        paths_more: 0,
        ops: vec![("op-1".to_string(), "done"), ("op-2".to_string(), "rolled-back")],
        session: Some("s-9".to_string()),
    }
}

fn report() -> Report {
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Conflict,
        outcome: "conflicted".to_string(),
        lines: vec!["conflicted: commit abc did not apply".to_string(), "  src/a.rs".to_string()],
        owner: None,
        next: "ccwuji resolve".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn full_record_in_member_order() {
    assert_eq!(
        moot_record(&parts(), &report()),
        "{\"ccwuji\":\"0.4.2\",\"time\":\"2026-12-10T09:30:00Z\",\"kinds\":[\"conflict\",\"recovery\"],\
         \"verb\":\"join\",\"outcome\":\"conflicted\",\"exit\":1,\"repo\":\"/r/.git\",\"folder\":\"/r/req\",\
         \"zone\":\"core\",\"request\":\"fix-1\",\"actor\":\"agent-7\",\
         \"why\":\"conflicted: commit abc did not apply\",\"owner\":null,\"next\":\"ccwuji resolve\",\
         \"paths\":[\"src/a.rs\",\"src/\\\"b\\\".rs\"],\"paths_more\":0,\
         \"ops\":[{\"op\":\"op-1\",\"closed\":\"done\"},{\"op\":\"op-2\",\"closed\":\"rolled-back\"}],\"session\":\"s-9\"}"
    );
}

#[test]
fn unknown_members_are_null() {
    let parts = RecordParts {
        kinds: vec![MootKind::Refusal],
        facts: MootFacts::default(),
        paths: Vec::new(),
        ops: Vec::new(),
        session: None,
        ..parts()
    };
    let answer = Report {
        verb: "land".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: Vec::new(),
        owner: Some("the zone's coordinator".to_string()),
        next: "ccwuji status".to_string(),
        fields: Vec::new(),
    };
    assert_eq!(
        moot_record(&parts, &answer),
        "{\"ccwuji\":\"0.4.2\",\"time\":\"2026-12-10T09:30:00Z\",\"kinds\":[\"refusal\"],\"verb\":\"land\",\
         \"outcome\":\"refused\",\"exit\":3,\"repo\":null,\"folder\":null,\"zone\":null,\"request\":null,\
         \"actor\":\"\",\"why\":null,\"owner\":\"the zone's coordinator\",\"next\":\"ccwuji status\",\
         \"paths\":[],\"paths_more\":0,\"ops\":[],\"session\":null}"
    );
}

#[test]
fn fifty_paths_and_one_left_out() {
    let paths: Vec<String> = (1..=50).map(|n| format!("p{n}")).collect();
    let record = moot_record(&RecordParts { paths, paths_more: 1, ..parts() }, &report());
    assert!(record.contains(",\"paths\":[\"p1\",\"p2\",\"p3\","), "{record}");
    assert!(record.contains(",\"p49\",\"p50\"],\"paths_more\":1,\"ops\":"), "{record}");
    let listed = record.split("\"paths\":[").nth(1).and_then(|rest| rest.split(']').next()).unwrap_or("");
    assert_eq!(listed.split(',').count(), 50, "{record}");
}

#[test]
fn marked_next_words_are_raw_as_in_json() {
    let rows = [
        (
            "next",
            Report { next: format!("ccwuji log --key {}", next_word("a b\"c")), ..report() },
            ",\"next\":\"ccwuji log --key a b\\\"c\",",
            true,
        ),
        (
            "why",
            Report { lines: vec![format!("refused: zone {} is paused", next_word("my zone"))], ..report() },
            ",\"why\":\"refused: zone my zone is paused\",",
            false,
        ),
    ];
    let mut failures = Vec::new();
    for (name, answer, member, in_json) in rows {
        let record = moot_record(&parts(), &answer);
        if !record.contains(member) {
            failures.push(format!("{name}: {record}"));
        }
        if in_json && !render_json(&answer).contains(member) {
            failures.push(format!("{name}: --json writes a different member"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
