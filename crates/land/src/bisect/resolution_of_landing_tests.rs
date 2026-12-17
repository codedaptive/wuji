// codechi:test rit
//! resolution_of_landing: the newest done land op whose last move ends at the commit decides; its resolution
//! value is the answer, a missing value, a non-done phase, a move ending elsewhere or a newer plain op answers
//! Ok(None), and a value that is not a commit id is a refusal naming the op, the commit and the value.

use gitio::{GitError, Oid};
use oplog::{OpPhase, OpRecord, OpResult, RefMove, ValuedRecord};

use super::resolution_of_landing;

const COMMIT: &str = "cccccccccccccccccccccccccccccccccccccccc";
const ELSEWHERE: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const RESOLUTION: &str = "9999999999999999999999999999999999999999";

/// A row: its name, the records, and what resolution_of_landing answers for COMMIT.
type Row = (&'static str, Vec<ValuedRecord>, Result<Option<Oid>, GitError>);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

/// A land op record in `phase` whose last move sets the integration ref to `last_new`, after a first move
/// of another ref to ELSEWHERE, with `values` beside it.
fn land(phase: OpPhase, last_new: &str, values: &[(&str, &str)]) -> ValuedRecord {
    let result = match phase {
        OpPhase::Intent => None,
        OpPhase::Done => Some(OpResult::Moved),
        OpPhase::Failed => Some(OpResult::StepRefused { why: "refused".to_string() }),
    };
    ValuedRecord {
        record: OpRecord {
            op_id: "op-1".to_string(),
            key: "key-1".to_string(),
            kind: "land".to_string(),
            actor: "tester".to_string(),
            reason: "landing".to_string(),
            at: 1_700_000_000,
            phase,
            moves: vec![
                RefMove { refname: "refs/wuji/landing".to_string(), old: None, new: oid(ELSEWHERE) },
                RefMove { refname: "refs/heads/integration".to_string(), old: None, new: oid(last_new) },
            ],
            result,
        },
        values: values.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(),
    }
}

#[test]
fn resolution_of_landing_reads_the_newest_done_land_op_ending_at_the_commit() {
    let resolved = &[("resolved_paths", "a.txt"), ("resolution", RESOLUTION)][..];
    let mut other_kind = land(OpPhase::Done, COMMIT, resolved);
    other_kind.record.kind = "join".to_string();
    let mut first_move_only = land(OpPhase::Done, ELSEWHERE, resolved);
    first_move_only.record.moves[0].new = oid(COMMIT);
    let rows: Vec<Row> = vec![
        ("done land op with a resolution", vec![land(OpPhase::Done, COMMIT, resolved)], Ok(Some(oid(RESOLUTION)))),
        ("done land op without values", vec![land(OpPhase::Done, COMMIT, &[])], Ok(None)),
        ("no op ending at the commit", vec![land(OpPhase::Done, ELSEWHERE, resolved)], Ok(None)),
        ("only a move before the last ends at the commit", vec![first_move_only], Ok(None)),
        ("empty log", vec![], Ok(None)),
        ("intent with a resolution", vec![land(OpPhase::Intent, COMMIT, resolved)], Ok(None)),
        ("failed with a resolution", vec![land(OpPhase::Failed, COMMIT, resolved)], Ok(None)),
        ("another kind with a resolution", vec![other_kind], Ok(None)),
        (
            "newer plain done op after an older resolved one",
            vec![land(OpPhase::Done, COMMIT, resolved), land(OpPhase::Done, COMMIT, &[])],
            Ok(None),
        ),
        (
            "newer resolved done op after an older plain one",
            vec![land(OpPhase::Done, COMMIT, &[]), land(OpPhase::Done, COMMIT, resolved)],
            Ok(Some(oid(RESOLUTION))),
        ),
        (
            "unparseable resolution",
            vec![land(OpPhase::Done, COMMIT, &[("resolution", "not-an-oid")])],
            Err(GitError {
                args: Vec::new(),
                code: None,
                stderr: "the land op op-1 that landed cccccccccccccccccccccccccccccccccccccccc records a resolution \
                         that is not a commit id: not-an-oid"
                    .to_string(),
            }),
        ),
    ];
    for (name, records, expected) in rows {
        assert_eq!(resolution_of_landing(&records, &oid(COMMIT)), expected, "{name}");
    }
}
