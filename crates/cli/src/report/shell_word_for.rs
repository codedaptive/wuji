//! shell_word_for: one word of a next, quoted only when it needs it, for the shell of the platform named: a POSIX
//! shell on Unix, PowerShell on Windows.

/// The word unchanged when it is non-empty and made only of ASCII letters, digits and `- _ . / , : @ = + %`;
/// otherwise the word in single quotes (the empty word prints `''`), each single quote in it written `'\''` for a
/// POSIX shell, or doubled (`''`) for PowerShell when `windows` (SPEC-cli 01 "Output"; SPEC-platforms, On Windows
/// 12). A backslash is not safe, so a path with a backslash is always quoted.
pub fn shell_word_for(word: &str, windows: bool) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "-_./,:@=+%".contains(c);
    if !word.is_empty() && word.chars().all(safe) {
        return word.to_string();
    }
    let quote = if windows { "''" } else { r"'\''" };
    format!("'{}'", word.replace('\'', quote))
}
