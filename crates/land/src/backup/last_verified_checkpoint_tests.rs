// codechi:test zut
use super::last_verified_checkpoint;
use wuji_types::Oid;
use wuji_types::{MarkedRecord, OpPhase, OpRecord, OpResult, RefMove};

const BRANCH: &str = "refs/heads/req/z/r";

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn record(kind: &str, phase: OpPhase, remote: Option<&str>, refname: &str, new: char) -> MarkedRecord {
    let result = match phase {
        OpPhase::Intent => None,
        OpPhase::Done => Some(OpResult::Moved),
        OpPhase::Failed => Some(OpResult::NotMoved { refs: Vec::new() }),
    };
    MarkedRecord {
        record: OpRecord {
            op_id: "op".to_string(),
            key: "k".to_string(),
            kind: kind.to_string(),
            actor: "1@a".to_string(),
            reason: "r".to_string(),
            at: 1,
            phase,
            moves: vec![RefMove { refname: refname.to_string(), old: None, new: oid(new) }],
            result,
        },
        values: Vec::new(),
        remote: remote.map(str::to_string),
    }
}

fn push(phase: OpPhase, new: char) -> MarkedRecord {
    record("save-push", phase, Some("origin"), BRANCH, new)
}

#[test]
fn only_the_newest_done_push_of_the_kind_remote_and_branch_counts() {
    let older_done = push(OpPhase::Done, '1');
    let newest_done = push(OpPhase::Done, '2');
    let failed = push(OpPhase::Failed, '3');
    let open = push(OpPhase::Intent, '4');
    let plain_save = record("save", OpPhase::Done, None, BRANCH, '5');
    let join = record("join", OpPhase::Done, Some("origin"), BRANCH, '6');
    let other_remote = record("save-push", OpPhase::Done, Some("mirror"), BRANCH, '7');
    let unmarked = record("save-push", OpPhase::Done, None, BRANCH, '8');
    let other_ref = record("save-push", OpPhase::Done, Some("origin"), "refs/heads/req/z/other", '9');
    let other_kind = record("push", OpPhase::Done, Some("origin"), BRANCH, 'a');
    let both_kinds = vec![other_kind.clone(), older_done.clone()];
    assert_eq!(last_verified_checkpoint(&both_kinds, "push", "origin", BRANCH), Some(oid('a')));
    let cases: Vec<(&str, Vec<MarkedRecord>, Option<Oid>)> = vec![
        ("none", vec![], None),
        ("push ignored", vec![older_done.clone(), other_kind.clone()], Some(oid('1'))),
        ("only push", vec![other_kind], None),
        ("newest done wins", vec![older_done.clone(), newest_done.clone()], Some(oid('2'))),
        ("older done when newer is last", vec![newest_done.clone(), older_done.clone()], Some(oid('1'))),
        ("failed ignored", vec![older_done.clone(), failed.clone()], Some(oid('1'))),
        ("open intent ignored", vec![older_done.clone(), open.clone()], Some(oid('1'))),
        ("only failed and open", vec![failed, open], None),
        ("plain save ignored", vec![older_done.clone(), plain_save.clone()], Some(oid('1'))),
        ("join ignored", vec![older_done.clone(), join.clone()], Some(oid('1'))),
        ("only save and join", vec![plain_save, join], None),
        ("other remote ignored", vec![older_done.clone(), other_remote.clone()], Some(oid('1'))),
        ("unmarked ignored", vec![older_done.clone(), unmarked.clone()], Some(oid('1'))),
        ("other ref ignored", vec![older_done, other_ref.clone()], Some(oid('1'))),
        ("only other remote, unmarked, other ref", vec![other_remote, unmarked, other_ref], None),
    ];
    for (case, records, expected) in cases {
        assert_eq!(last_verified_checkpoint(&records, "save-push", "origin", BRANCH), expected, "{case}");
    }
}
