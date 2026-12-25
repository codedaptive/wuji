// codechi:test zut
use wuji_types::OpCaller;
use wuji_types::{encode_marked_record, Oid, OpPhase, OpRecord, OpResult, RefMove};

pub(super) fn movement(name: &str, old: Option<&Oid>, new: &Oid) -> RefMove {
    RefMove { refname: name.into(), old: old.cloned(), new: new.clone() }
}

pub(super) fn caller(key: &str) -> OpCaller {
    OpCaller { key: key.into(), actor: "agent".into(), reason: "back out".into() }
}

pub(super) fn line(id: &str, phase: OpPhase, moves: &[RefMove]) -> String {
    encode_marked_record(&record(id, "join", phase, moves), &[], None) + "\n"
}

pub(super) fn record(id: &str, kind: &str, phase: OpPhase, moves: &[RefMove]) -> OpRecord {
    OpRecord {
        op_id: id.into(), key: format!("key-{id}"), kind: kind.into(), actor: format!("by-{id}"),
        reason: "merge".into(), phase, at: 1, moves: moves.to_vec(),
        result: match phase {
            OpPhase::Intent => None,
            OpPhase::Done => Some(OpResult::Moved),
            OpPhase::Failed => Some(OpResult::NotMoved { refs: vec![] }),
        },
    }
}
