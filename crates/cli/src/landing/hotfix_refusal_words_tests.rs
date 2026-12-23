// codechi:test zut

use gitio::PushRefusal;
use land::HotfixRefusal;

use super::hotfix_refusal_words;

#[test]
fn hotfix_refusal_words_cases() {
    for (refusal, expected) in [
        (HotfixRefusal::Push(PushRefusal::StaleLease), "its value was not the one leased"),
        (HotfixRefusal::Push(PushRefusal::Other("quota".into())), "git's summary was quota"),
        (HotfixRefusal::Guard("the origin's rule lacks publish-proof".into()), "the origin's rule lacks publish-proof"),
    ] {
        assert_eq!(hotfix_refusal_words(&refusal), expected, "{refusal:?}");
    }
}
