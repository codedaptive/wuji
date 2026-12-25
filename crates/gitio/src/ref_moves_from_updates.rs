use ccvcslib::{Expected, RefMove, Revision};
use wuji_types::{Oid, RefUpdate};

pub(crate) fn ref_moves_from_updates(updates: &[RefUpdate]) -> Vec<RefMove> {
    updates
        .iter()
        .map(|update| RefMove {
            name: update.refname.clone(),
            expected: match update.old.as_ref().filter(|old| !old.is_zero()) {
                Some(old) => Expected::At(revision(old)),
                None => Expected::MustNotExist,
            },
            new: (!update.new.is_zero()).then(|| revision(&update.new)),
        })
        .collect()
}

fn revision(oid: &Oid) -> Revision {
    Revision(oid.as_str().to_string())
}
