use wuji_types::Oid;

use super::{CopyVerdict, Relation};

pub(crate) fn judge_copy(found: Option<&Oid>, relation: Relation, record_holds: bool) -> Option<CopyVerdict> {
    if found.is_none() {
        return Some(CopyVerdict::Create);
    }
    match relation {
        Relation::Same | Relation::Ahead => Some(CopyVerdict::Present),
        Relation::Behind => Some(CopyVerdict::Stale),
        Relation::Diverged if record_holds => Some(CopyVerdict::Divergent),
        Relation::Diverged => None,
        Relation::Unknown => Some(CopyVerdict::Unknown),
    }
}
