//! THE_REPEAT: the mark that stands in a Report's next for the command line as it was run.

/// Stands in a next for the command line as run, filled by the shell (shell/fill_repeat.rs) before the report is
/// rendered. A Unicode noncharacter, beside NEXT_WORD_MARKS.
pub(crate) const THE_REPEAT: &str = "\u{FDD3}";
