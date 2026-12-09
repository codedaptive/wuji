//! backup_intent_closes: how a backup settles the land-backup intents an earlier run of this host left open, from
//! what the remote holds. recover leaves a remote intent open, so backup, which reads the remote, settles it.
//! backup_intent_closes_tests cover it.

use gitio::Oid;
use oplog::{open_marked_intents, IntentClose, MarkedRecord, RefMove};

use crate::guard::is_zero;

/// Each open intent in `records` (open_marked_intents) of kind `land-backup`, marked with `remote`, whose key starts
/// `land-backup:<host>:`, in log order, with its close: Done when every move is at its new value in `listed`
/// (ls-remote's (id, name) list), a null new (all zeros, a delete) meaning the ref is absent there; otherwise
/// Failed naming, in move order, each move not at its new value with what `listed` holds (None: absent). An intent
/// with no moves is Done: it named nothing to compare.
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
        .map(|m| (m.record.op_id.clone(), close(&m.record.moves, listed)))
        .collect()
}

fn close(moves: &[RefMove], listed: &[(Oid, String)]) -> IntentClose {
    let refs: Vec<(String, Option<Oid>)> = moves
        .iter()
        .filter_map(|m| {
            let held = listed.iter().find(|(_, name)| *name == m.refname).map(|(oid, _)| oid.clone());
            let wanted = (!is_zero(&m.new)).then_some(&m.new);
            (held.as_ref() != wanted).then(|| (m.refname.clone(), held))
        })
        .collect();
    if refs.is_empty() {
        IntentClose::Done
    } else {
        IntentClose::Failed { refs }
    }
}
