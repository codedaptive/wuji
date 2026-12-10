//! next_word: a word a next fills in, marked when a shell would need it quoted.

use super::{shell_word_for, NEXT_WORD_MARKS};

/// The form a producer puts a word a next fills in (a path, ref, id or name) into its next (SPEC-cli 01 "Output"):
/// the word unchanged when it needs no quoting on any platform (shell_word_for's safe set is the same for both),
/// otherwise the word between NEXT_WORD_MARKS' open and close, with escape before each of the three marks inside
/// it, so fill_next_words gets the word back exactly. render_plain prints a marked word quoted (shell_word),
/// render_json writes it raw.
pub fn next_word(word: &str) -> String {
    if shell_word_for(word, false) == word {
        return word.to_string();
    }
    let (open, close, escape) = NEXT_WORD_MARKS;
    let mut out = String::from(open);
    for c in word.chars() {
        if c == open || c == close || c == escape {
            out.push(escape);
        }
        out.push(c);
    }
    out.push(close);
    out
}
