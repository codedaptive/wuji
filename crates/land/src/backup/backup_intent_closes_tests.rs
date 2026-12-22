// codechi:test rit
//! backup_intent_closes on marked logs built by hand: each close from the listed remote, and which open intents are
//! this host's land-backup intents on this remote.

use super::backup_intent_closes;
use gitio::Oid;
use oplog::{IntentClose, MarkedRecord, OpPhase, OpRecord, OpResult, RefMove};

const A: &str = "refs/wuji-backup/h1/heads/zone/a";
const B: &str = "refs/wuji-backup/h1/heads/req/b";

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn mv(refname: &str, new: char) -> RefMove {
    RefMove { refname: refname.to_string(), old: None, new: oid(new) }
}

fn marked(
    op_id: &str,
    key: &str,
    kind: &str,
    phase: OpPhase,
    moves: Vec<RefMove>,
    remote: Option<&str>,
) -> MarkedRecord {
    let result = match phase {
        OpPhase::Intent => None,
        OpPhase::Done => Some(OpResult::Moved),
        OpPhase::Failed => Some(OpResult::NotMoved { refs: Vec::new() }),
    };
    MarkedRecord {
        record: OpRecord {
            op_id: op_id.to_string(),
            key: key.to_string(),
            kind: kind.to_string(),
            actor: "1@a".to_string(),
            reason: "r".to_string(),
            at: 1,
            phase,
            moves,
            result,
        },
        values: Vec::new(),
        remote: remote.map(str::to_string),
    }
}

fn intent(op_id: &str, moves: Vec<RefMove>) -> MarkedRecord {
    marked(op_id, &format!("land-backup:h1:{op_id}"), "land-backup", OpPhase::Intent, moves, Some("origin"))
}

fn listed(refs: &[(char, &str)]) -> Vec<(Oid, String)> {
    refs.iter().map(|(digit, name)| (oid(*digit), name.to_string())).collect()
}

/// One row: what the case shows, the intent's moves, what ls-remote lists, the close expected.
type Row = (&'static str, Vec<RefMove>, Vec<(Oid, String)>, IntentClose);

#[test]
fn closes_each_leftover_done_when_every_ref_is_at_new_else_failed_naming_the_others() {
    let rows: Vec<Row> = vec![
        ("all at new", vec![mv(A, 'a'), mv(B, 'b')], listed(&[('a', A), ('b', B)]), IntentClose::Done),
        ("a deleted ref absent", vec![mv(A, 'a'), mv(B, '0')], listed(&[('a', A)]), IntentClose::Done),
        (
            "a deleted ref still present",
            vec![mv(A, '0')],
            listed(&[('c', A)]),
            IntentClose::Failed { refs: vec![(A.to_string(), Some(oid('c')))] },
        ),
        (
            "one ref at another value",
            vec![mv(A, 'a'), mv(B, 'b')],
            listed(&[('a', A), ('c', B)]),
            IntentClose::Failed { refs: vec![(B.to_string(), Some(oid('c')))] },
        ),
        (
            "a set ref absent",
            vec![mv(A, 'a')],
            listed(&[]),
            IntentClose::Failed { refs: vec![(A.to_string(), None)] },
        ),
        ("no moves", vec![], listed(&[('c', A)]), IntentClose::Done),
    ];
    for (case, moves, remote, expected) in rows {
        let closes = backup_intent_closes(&[intent("op-1", moves)], "h1", "origin", &remote);
        assert_eq!(closes, vec![("op-1".to_string(), expected)], "{case}");
    }
}

#[test]
fn lists_only_this_hosts_open_land_backup_intents_on_this_remote_in_log_order() {
    let records = vec![
        intent("first", vec![mv(A, 'a')]),
        marked("other-host", "land-backup:h2:other-host", "land-backup", OpPhase::Intent, vec![], Some("origin")),
        marked("other-remote", "land-backup:h1:other-remote", "land-backup", OpPhase::Intent, vec![], Some("mirror")),
        marked("unmarked", "land-backup:h1:unmarked", "land-backup", OpPhase::Intent, vec![], None),
        marked("other-kind", "land-backup:h1:other-kind", "land-publish", OpPhase::Intent, vec![], Some("origin")),
        intent("closed", vec![]),
        marked("closed", "land-backup:h1:closed", "land-backup", OpPhase::Done, vec![], Some("origin")),
        intent("second", vec![mv(B, 'b')]),
    ];
    let closes = backup_intent_closes(&records, "h1", "origin", &listed(&[('a', A)]));
    assert_eq!(
        closes,
        vec![
            ("first".to_string(), IntentClose::Done),
            ("second".to_string(), IntentClose::Failed { refs: vec![(B.to_string(), None)] }),
        ]
    );
}
