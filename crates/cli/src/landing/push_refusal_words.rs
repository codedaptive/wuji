use wuji_types::PushRefusal;

pub(crate) fn push_refusal_words(refusal: &PushRefusal) -> String {
    match refusal {
        PushRefusal::StaleLease => "its value was not the one leased".to_string(),
        PushRefusal::NonFastForward => "it is not a fast-forward".to_string(),
        PushRefusal::Hook => "a hook on the remote declined it".to_string(),
        PushRefusal::Other(summary) => format!("git's summary was {summary}"),
    }
}
