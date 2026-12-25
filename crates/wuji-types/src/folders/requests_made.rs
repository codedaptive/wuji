use std::collections::BTreeSet;

use crate::{OpPhase, OpRecord};

pub fn requests_made(ops: &[OpRecord], zone: &str) -> u64 {
    let prefix = format!("refs/heads/req/{zone}/");
    let made = ops
        .iter()
        .filter(|op| op.phase == OpPhase::Done && op.kind == "folder-branch")
        .flat_map(|op| op.moves.iter())
        .filter(|refmove| refmove.old.is_none() && refmove.refname.starts_with(&prefix))
        .map(|refmove| refmove.refname.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    u64::try_from(made).unwrap_or(u64::MAX)
}
