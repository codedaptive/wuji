use verbs::report::bare_word;

pub fn shell_word_for(word: &str, windows: bool) -> String {
    if bare_word(word) {
        return word.to_string();
    }
    let quote = if windows { "''" } else { r"'\''" };
    format!("'{}'", word.replace('\'', quote))
}
