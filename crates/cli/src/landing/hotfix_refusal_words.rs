use wuji_types::HotfixRefusal;

use super::push_refusal_words;

pub(crate) fn hotfix_refusal_words(refusal: &HotfixRefusal) -> String {
    match refusal {
        HotfixRefusal::Push(refusal) => push_refusal_words(refusal),
        HotfixRefusal::Guard(text) => text.clone(),
    }
}
