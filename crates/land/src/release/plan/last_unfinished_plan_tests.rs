use wuji_types::{Oid, OpPhase, OpRecord, ValuedLog, ValuedRecord};

use super::{last_unfinished_plan, UnfinishedPlan};
use crate::release::policy::LineVersion;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const P1: &str = "1111111111111111111111111111111111111111";
const P2: &str = "2222222222222222222222222222222222222222";

fn record(kind: &str, op_id: &str, at: u64, values: &[(&str, &str)]) -> ValuedRecord {
    ValuedRecord {
        record: OpRecord {
            op_id: op_id.to_string(),
            key: format!("{kind}/{op_id}/{at}"),
            kind: kind.to_string(),
            actor: "bob".to_string(),
            reason: String::new(),
            at,
            phase: OpPhase::Done,
            moves: vec![],
            result: None,
        },
        values: values.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
    }
}

fn write(op_id: &str, at: u64, version: &str, policy: &str) -> ValuedRecord {
    let (develop, candidate) = (format!("develop={A}"), format!("candidate={B}"));
    record("add-release", op_id, at, &[
        ("release.version", version), ("release.policy", policy), ("release.remote", "origin"),
        ("release.remote", "backup"), ("release.start", &develop), ("release.start", &candidate),
        ("release.step", "write"),
    ])
}

fn end(op_id: &str, at: u64, ending: &str) -> ValuedRecord {
    record("add-release", op_id, at, &[
        ("release.version", "1.3"), ("release.policy", P2), ("release.remote", "origin"),
        ("release.step", "end"), ("release.ending", ending),
    ])
}

fn plan(op_id: &str, at: u64, policy: &str) -> Option<UnfinishedPlan> {
    Some(UnfinishedPlan {
        op_id: op_id.to_string(),
        at,
        policy_commit: Oid::parse(policy).unwrap(),
        remotes: vec!["origin".to_string(), "backup".to_string()],
        starts: vec![
            ("develop".to_string(), Oid::parse(A).unwrap()),
            ("candidate".to_string(), Oid::parse(B).unwrap()),
        ],
    })
}

#[test]
fn last_unfinished_plan_finds_the_newest_plan_still_open() {
    let finisher = record("add-release", "op-2", 300, &[
        ("release.version", "1.3"), ("release.step", "end"), ("release.ending", "already-open"),
        ("release.finishes", "op-1"),
    ]);
    let rows: Vec<(&str, Vec<ValuedRecord>, Option<UnfinishedPlan>)> = vec![
        ("a killed run with a write record is the plan, at its first record",
         vec![record("add-release", "op-1", 90, &[("release.version", "1.3")]), write("op-1", 100, "1.3", P1)],
         plan("op-1", 90, P1)),
        ("a stopped plan is unfinished", vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped")],
         plan("op-1", 100, P1)),
        ("a refusal alone is never a plan", vec![end("op-1", 100, "refused")], None),
        ("a refusal under a new policy never becomes the plan",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped"), end("op-2", 200, "refused")],
         plan("op-1", 100, P1)),
        ("a dry run never becomes the plan",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped"), end("op-2", 200, "dry-run")],
         plan("op-1", 100, P1)),
        ("a plan ended opened is finished", vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "opened")], None),
        ("a plan ended already open is finished",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "already-open")], None),
        ("an AlreadyOpen run's finishes marker finishes the plan",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped"), finisher], None),
        ("the newest plan finished means none",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped"), write("op-2", 200, "1.3", P2),
              end("op-2", 210, "opened")],
         None),
        ("the newest unfinished plan answers",
         vec![write("op-1", 100, "1.3", P1), end("op-1", 110, "stopped"), write("op-2", 200, "1.3", P2),
              end("op-2", 210, "stopped")],
         plan("op-2", 200, P2)),
        ("another version's plan is not this version's", vec![write("op-1", 100, "1.2", P1)], None),
        ("records of another kind are not runs",
         vec![record("land", "op-1", 100, &[("release.version", "1.3"), ("release.step", "write")])], None),
    ];
    let version = LineVersion { major: 1, minor: 3 };
    let failures: Vec<String> = rows
        .into_iter()
        .filter(|(_, records, want)| {
            let log = ValuedLog { records: records.clone(), torn_lines: vec![] };
            last_unfinished_plan(&log, &version) != *want
        })
        .map(|(name, ..)| name.to_string())
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
