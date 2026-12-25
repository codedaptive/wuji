use crate::{HistoryFilter, OpRecord};

pub fn history_matches(record: &OpRecord, filter: &HistoryFilter) -> bool {
    match filter {
        HistoryFilter::Ref(refname) => record.moves.iter().any(|m| m.refname == *refname),
        HistoryFilter::Key(key) => record.key == *key,
        HistoryFilter::Actor(actor) => record.actor == *actor,
    }
}
