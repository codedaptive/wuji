use wuji_types::{Op, RefMove};

pub(crate) fn records_op(zone_ref: &str, records: Vec<RefMove>, op_id: String, actor: &str, at: u64) -> Op {
    Op {
        key: format!("after-publish-records:{zone_ref}:{op_id}"),
        op_id,
        kind: "after-publish".to_string(),
        actor: actor.to_string(),
        reason: format!("after-publish deletes replay records of {zone_ref}"),
        at,
        moves: records,
    }
}
