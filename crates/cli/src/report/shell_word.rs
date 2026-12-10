//! shell_word: one word of a next, quoted for this platform's shell only when it needs it, so a path or folder with a
//! space or a quote pastes back as one argument.

use super::shell_word_for;

/// What render_plain fills each marked word of a next with (SPEC-cli 01 "Output"): shell_word_for with the
/// platform this binary was built for. The `--json` form keeps those words raw (render_json), and a report's other
/// lines keep theirs raw too.
pub fn shell_word(word: &str) -> String {
    shell_word_for(word, cfg!(windows))
}
