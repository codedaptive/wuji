pub fn sentence_refusal(sentence: &str) -> Option<&'static str> {
    if sentence.trim().is_empty() {
        Some("the sentence is empty or only whitespace")
    } else if sentence.contains(['\n', '\r']) {
        Some("the sentence holds a line break; a commit subject is one line")
    } else {
        None
    }
}
