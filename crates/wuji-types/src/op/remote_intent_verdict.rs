use super::{find_done_in, open_intents_in, MarkedRecord, RemoteIntentOutcome};

pub fn remote_intent_verdict(records: &[MarkedRecord], key: &str) -> Option<RemoteIntentOutcome> {
    if let Some(done) = find_done_in(records, key, |m| &m.record) {
        return Some(RemoteIntentOutcome::Repeated(done.clone()));
    }
    open_intents_in(records, |m| &m.record)
        .into_iter()
        .rev()
        .find(|m| m.record.key == key && m.is_remote_marked())
        .map(|m| RemoteIntentOutcome::AlreadyOpen(m.clone()))
}
