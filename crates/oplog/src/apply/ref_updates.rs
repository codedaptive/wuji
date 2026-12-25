use wuji_types::{RefMove, RefUpdate};

pub(crate) fn ref_updates(moves: &[RefMove]) -> Vec<RefUpdate> {
    moves
        .iter()
        .map(|m| RefUpdate {
            refname: m.refname.clone(),
            new: m.new.clone(),
            old: m.old.clone(),
        })
        .collect()
}
