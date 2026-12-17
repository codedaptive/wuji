// codechi:test rit
use super::open_intent_in_lines::open_intent_in_lines;
use crate::store::{encode_marked_record, OpPhase, OpRecord, OpResult, OplogError, RefMove};
use gitio::Oid;

fn moves(old: &str, new: &str, name: &str) -> Vec<RefMove> {
    vec![RefMove { refname: name.into(), old: Some(Oid::parse(old).unwrap()), new: Oid::parse(new).unwrap() }]
}

fn line(id: &str, phase: OpPhase, moves: Vec<RefMove>, remote: Option<&str>, valued: bool) -> Vec<u8> {
    let result = match phase {
        OpPhase::Intent => None,
        OpPhase::Done => Some(OpResult::Moved),
        OpPhase::Failed => Some(OpResult::NotMoved { refs: vec![] }),
    };
    let record = OpRecord {
        op_id: id.into(), key: format!("key-{id}"), kind: if valued { "push" } else { "land" }.into(), actor: "a".into(),
        reason: "test".into(), at: 1, phase, moves, result,
    };
    let values = if valued { vec![("name".into(), "value".into())] } else { vec![] };
    encode_marked_record(&record, &values, remote).into_bytes()
}

enum Expected { Moves(Option<Vec<RefMove>>), Malformed, Refused }

#[test]
fn open_intent_in_lines_cases() {
    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
    let first = moves(A, B, "refs/heads/main");
    let second = moves(B, C, "refs/heads/integration");
    let intent = line("op-1", OpPhase::Intent, first.clone(), None, false);
    let done = line("op-1", OpPhase::Done, first.clone(), None, false);
    let failed = line("op-1", OpPhase::Failed, first.clone(), None, false);
    let other = line("op-2", OpPhase::Intent, second.clone(), None, false);
    let third = line("op-3", OpPhase::Intent, first.clone(), None, false);
    let third_done = line("op-3", OpPhase::Done, first.clone(), None, false);
    let mut utf8 = b"{\"op_id\":\"".to_vec(); utf8.push(0xc3);
    let cases = vec![
        ("open", vec![Ok(intent.clone())], "op-1", Expected::Moves(Some(first.clone()))),
        ("done", vec![Ok(intent.clone()), Ok(done.clone())], "op-1", Expected::Moves(None)),
        ("failed", vec![Ok(intent.clone()), Ok(failed)], "op-1", Expected::Moves(None)),
        ("unknown", vec![Ok(intent.clone())], "op-9", Expected::Moves(None)),
        ("other open", vec![Ok(intent.clone()), Ok(other.clone()), Ok(third.clone()), Ok(third_done.clone())], "op-2", Expected::Moves(Some(second.clone()))),
        ("other closed", vec![Ok(intent.clone()), Ok(other), Ok(third), Ok(third_done)], "op-3", Expected::Moves(None)),
        ("closer before intent", vec![Ok(done), Ok(line("op-1", OpPhase::Intent, second.clone(), None, false))], "op-1", Expected::Moves(Some(second))),
        ("empty moves", vec![Ok(line("op-1", OpPhase::Intent, vec![], None, false))], "op-1", Expected::Moves(Some(vec![]))),
        ("marked valued closer", vec![Ok(intent.clone()), Ok(line("op-1", OpPhase::Failed, vec![], Some("origin"), true))], "op-1", Expected::Moves(None)),
        ("marked intent", vec![Ok(line("op-1", OpPhase::Intent, first.clone(), Some("origin"), true))], "op-1", Expected::Moves(Some(first.clone()))),
        ("torn json", vec![Ok(intent.clone()), Ok(b"{\"op_id\":\"torn".to_vec())], "op-1", Expected::Moves(Some(first.clone()))),
        ("torn utf8", vec![Ok(intent.clone()), Ok(utf8)], "op-1", Expected::Moves(Some(first.clone()))),
        ("malformed newer", vec![Ok(intent.clone()), Ok(b"nope".to_vec())], "op-1", Expected::Malformed),
        ("malformed older", vec![Ok(b"nope".to_vec()), Ok(intent.clone())], "op-1", Expected::Moves(Some(first.clone()))),
        ("error older", vec![Err(OplogError::StepRefused { why: "sentinel".into() }), Ok(intent.clone())], "op-1", Expected::Moves(Some(first))),
        ("error newer", vec![Ok(intent), Err(OplogError::StepRefused { why: "sentinel".into() })], "op-1", Expected::Refused),
    ];
    for (name, lines, id, expected) in cases {
        let answer = open_intent_in_lines(lines.into_iter().rev(), id);
        match expected {
            Expected::Moves(moves) => assert_eq!(answer.unwrap(), moves, "{name}"),
            Expected::Malformed => assert!(matches!(answer, Err(OplogError::Malformed { line: None, .. })), "{name}: {answer:?}"),
            Expected::Refused => assert!(matches!(answer, Err(OplogError::StepRefused { ref why }) if why == "sentinel"), "{name}: {answer:?}"),
        }
    }
}

#[test]
fn open_intent_in_lines_does_not_pull_past_the_match() {
    let intent = line("op-1", OpPhase::Intent, vec![], None, false);
    let lines = std::iter::once(Ok(intent)).chain(std::iter::from_fn(|| -> Option<Result<Vec<u8>, OplogError>> {
        panic!("iterator read past the match")
    }));
    assert_eq!(open_intent_in_lines(lines, "op-1").unwrap(), Some(vec![]));
}
