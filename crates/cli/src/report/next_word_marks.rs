//! NEXT_WORD_MARKS: the marks that set a fill-in word apart inside a Report's next.
//! A bare constant; next_word_tests and fill_next_words_tests exercise it.

/// The open, close and escape marks of a fill-in word inside a Report's next (next_word puts them in,
/// fill_next_words takes them out): open and close go around the word, and escape goes before each of the three
/// inside it, so any word, these characters included, comes back exactly. They are Unicode noncharacters, reserved
/// for a program's internal use.
pub const NEXT_WORD_MARKS: (char, char, char) = ('\u{FDD0}', '\u{FDD1}', '\u{FDD2}');
