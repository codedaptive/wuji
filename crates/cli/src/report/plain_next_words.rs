use verbs::report::fill_next_words;

pub(crate) fn plain_next_words(text: &str) -> String {
    fill_next_words(text, str::to_string)
}
