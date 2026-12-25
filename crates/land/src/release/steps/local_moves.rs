use wuji_types::RefMove;

use crate::release::plan::JudgedStore;

pub(crate) fn local_moves(local: &JudgedStore) -> Vec<RefMove> {
    local
        .copies
        .iter()
        .map(|copy| RefMove {
            refname: format!("refs/heads/{}", copy.branch),
            old: copy.found.clone(),
            new: copy.found.clone().unwrap_or_else(|| copy.reference.clone()),
        })
        .collect()
}
