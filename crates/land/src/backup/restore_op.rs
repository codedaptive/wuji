use wuji_types::{Oid, Op, RefMove};

pub(crate) fn restore_op(host: &str, created: &[(String, Oid)], op_id: String, actor: &str, at: u64) -> Op {
    Op {
        key: format!("land-restore-backup:{host}:{op_id}"),
        op_id,
        kind: "land-restore-backup".to_string(),
        actor: actor.to_string(),
        reason: match created.len() {
            1 => format!("restore_backup creates 1 local ref from host {host}'s backup"),
            n => format!("restore_backup creates {n} local refs from host {host}'s backup"),
        },
        at,
        moves: created
            .iter()
            .map(|(refname, oid)| RefMove { refname: refname.clone(), old: None, new: oid.clone() })
            .collect(),
    }
}
