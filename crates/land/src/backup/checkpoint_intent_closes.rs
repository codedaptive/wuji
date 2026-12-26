use super::intent_close;
use wuji_types::{open_marked_intents, IntentClose, MarkedRecord, Oid};

pub(crate) fn checkpoint_intent_closes(
    records: &[MarkedRecord],
    kind: &str,
    remote: &str,
    refname: &str,
    listed: &[(Oid, String)],
) -> Vec<(String, IntentClose)> {
    open_marked_intents(records)
        .into_iter()
        .filter(|m| m.record.kind == kind && m.remote.as_deref() == Some(remote)
            && m.record.moves.iter().any(|mv| mv.refname == refname))
        .map(|m| (m.record.op_id.clone(), intent_close(&m.record.moves, listed)))
        .collect()
}
