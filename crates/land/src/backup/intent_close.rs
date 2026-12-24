use wuji_types::{IntentClose, Oid, RefMove};

pub(crate) fn intent_close(moves: &[RefMove], listed: &[(Oid, String)]) -> IntentClose {
    let refs: Vec<(String, Option<Oid>)> = moves
        .iter()
        .filter_map(|m| {
            let held = listed.iter().find(|(_, name)| *name == m.refname).map(|(oid, _)| oid.clone());
            let wanted = (!m.new.is_zero()).then_some(&m.new);
            (held.as_ref() != wanted).then(|| (m.refname.clone(), held))
        })
        .collect();
    if refs.is_empty() {
        IntentClose::Done
    } else {
        IntentClose::Failed { refs }
    }
}
