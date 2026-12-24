// codechi:test zut
use super::backup_intent_closes;
use wuji_types::Oid;
use wuji_types::{IntentClose, MarkedRecord, OpPhase, OpRecord, OpResult, RefMove};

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
