use super::intent_close;
use wuji_types::{open_marked_intents, IntentClose, MarkedRecord, Oid};

pub(crate) fn backup_intent_closes(
    records: &[MarkedRecord],
    host: &str,
    remote: &str,
    listed: &[(Oid, String)],
) -> Vec<(String, IntentClose)> {
    let prefix = format!("land-backup:{host}:");
    open_marked_intents(records)
        .into_iter()
        .filter(|m| {
            m.record.kind == "land-backup" && m.remote.as_deref() == Some(remote) && m.record.key.starts_with(&prefix)
        })
        .map(|m| (m.record.op_id.clone(), intent_close(&m.record.moves, listed)))
        .collect()
}
