use std::str::Chars;

use super::NEXT_WORD_MARKS;

pub fn fill_next_words(next: &str, fill: impl Fn(&str) -> String) -> String {
    let (open, close, escape) = NEXT_WORD_MARKS;
    let mut out = String::new();
    let mut chars = next.chars();
    while let Some(c) = chars.next() {
        if c == open {
            let mut ahead = chars.clone();
            if let Some(word) = read_word(&mut ahead) {
                out.push_str(&fill(&word));
                chars = ahead;
            }
        } else if c != close && c != escape {
            out.push(c);
        }
    }
    out
}

fn read_word(chars: &mut Chars) -> Option<String> {
    let (open, close, escape) = NEXT_WORD_MARKS;
    let mut word = String::new();
    loop {
        match chars.next()? {
            c if c == close => return Some(word),
            c if c == escape => word.push(chars.next()?),
            c if c == open => return None,
            c => word.push(c),
        }
    }
}
