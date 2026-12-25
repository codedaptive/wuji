use super::{bare_word, NEXT_WORD_MARKS};

pub fn next_word(word: &str) -> String {
    if bare_word(word) {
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
