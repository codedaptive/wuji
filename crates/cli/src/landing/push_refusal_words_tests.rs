// codechi:test zut
use wuji_types::PushRefusal;

use super::push_refusal_words;

#[test]
fn push_refusal_words_cases() {
    for (reason, expected) in [
        (PushRefusal::StaleLease, "its value was not the one leased"),
        (PushRefusal::NonFastForward, "it is not a fast-forward"),
        (PushRefusal::Hook, "a hook on the remote declined it"),
        (PushRefusal::Other("quota".into()), "git's summary was quota"),
    ] {
        assert_eq!(push_refusal_words(&reason), expected, "{reason:?}");
    }
}
