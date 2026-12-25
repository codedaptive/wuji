use super::shell_word_for;

pub fn shell_word(word: &str) -> String {
    shell_word_for(word, cfg!(windows))
}
