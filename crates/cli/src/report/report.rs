//! What one run of a verb says, before it is rendered plain or as JSON.
//! A bare type; render_plain_tests and render_json_tests exercise it.

use super::{ExitCode, OutValue};

/// `verb` is "" when no verb was read. `outcome` is one word ("written", "already-done", "refused", "busy",
/// "usage", ...). `lines` say what happened, then where things stand; for a refusal, why. `owner` names who
/// owns the thing refused or busy. `next` is one step, without the "next: " prefix; a producer that builds it with
/// next_word has each word that needs quoting marked, and a producer that does not prints its words as they are,
/// unless its text holds a word in the form next_word writes (U+FDD0, the word, U+FDD1, with U+FDD2 before each of
/// the three marks inside it), which fill_next_words reads as a marked word.
/// `fields` are the extra --json members, in order; a Saved field also opens the plain form with its "[ccwuji]
/// tokens saved" line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub verb: String,
    pub exit: ExitCode,
    pub outcome: String,
    pub lines: Vec<String>,
    pub owner: Option<String>,
    pub next: String,
    pub fields: Vec<(String, OutValue)>,
}
