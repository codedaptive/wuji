use super::fill_next_words;

pub fn plain_next_words(text: &str) -> String {
    fill_next_words(text, str::to_string)
}
