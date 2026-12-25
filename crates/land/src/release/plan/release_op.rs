use wuji_types::{Op, RefMove};

use super::RecordStep;
use crate::release::policy::LineVersion;

pub(crate) fn release_op(
    op_id: &str,
    seq: u32,
    actor: &str,
    at: u64,
    version: Option<&LineVersion>,
    step: RecordStep,
    moves: Vec<RefMove>,
) -> Op {
    let version = version.map_or_else(|| "-".to_string(), |v| format!("{}.{}", v.major, v.minor));
    Op {
        op_id: op_id.to_string(),
        key: format!("add-release/{op_id}/{seq}"),
        kind: "add-release".to_string(),
        actor: actor.to_string(),
        reason: format!("add-release {version} {}", step.word()),
        at,
        moves,
    }
}
