use wuji_types::{IntentClose, Oid, PushRef};

pub(crate) fn push_close(refs: &[PushRef], landed: bool, seen: Option<&[Option<Oid>]>) -> IntentClose {
    if landed {
        return IntentClose::Done;
    }
    let named = refs.iter().zip(seen.unwrap_or_default());
    IntentClose::Failed { refs: named.map(|(sent, id)| (sent.refname.clone(), id.clone())).collect() }
}
