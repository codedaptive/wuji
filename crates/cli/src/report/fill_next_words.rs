//! fill_next_words: a next with each of its marked words filled in for the form it is printed in.

use std::str::Chars;

use super::NEXT_WORD_MARKS;

/// The next with each well-formed marked word replaced by `fill(word)` and every other character copied as it is.
/// A word begins at an open mark and is read up to the first close mark, an escape mark standing for the character
/// after it. An open whose text ends before a close, or right after an escape, begins no word: it and everything
/// after it are copied exactly as given. A close or escape outside a word is copied as it is.
pub fn fill_next_words(next: &str, fill: impl Fn(&str) -> String) -> String {
    let (open, _, _) = NEXT_WORD_MARKS;
    let mut out = String::new();
    let mut chars = next.chars();
    while let Some(c) = chars.next() {
        if c != open {
            out.push(c);
            continue;
        }
        let tail = chars.as_str();
        match read_word(&mut chars) {
            Some(word) => out.push_str(&fill(&word)),
            None => {
                out.push(open);
                out.push_str(tail);
            }
        }
    }
    out
}

/// The word after an open mark, read through its close mark; None when the text ends first.
fn read_word(chars: &mut Chars) -> Option<String> {
    let (_, close, escape) = NEXT_WORD_MARKS;
    let mut word = String::new();
    loop {
        match chars.next()? {
            c if c == close => return Some(word),
            c if c == escape => word.push(chars.next()?),
            c => word.push(c),
        }
    }
}
