use wuji_types::{IntentClose, Oid};

pub(crate) fn push_intent_close(remote: Option<&Oid>, landed: bool, refname: &str) -> IntentClose {
    if landed {
        return IntentClose::Done;
    }
    IntentClose::Failed { refs: vec![(refname.to_string(), remote.cloned())] }
}
