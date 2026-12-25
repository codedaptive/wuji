use std::str::Chars;

use super::NEXT_WORD_MARKS;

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
