//! The words of `ccwuji guard` after its globals, read into the sub-verb they ask for and install's chain folder.

use crate::args::{guard_sub_verb, GuardSub};

/// The first word is the sub-verb (guard_sub_verb). After `install`, `--chain <folder>` at most once, its value
/// non-empty; after `status`, nothing. The chain is None without `--chain`. The Err is the reason: guard_sub_verb's,
/// "--chain needs a value", "--chain needs a non-empty value", "--chain is given twice", or, naming the word, any
/// other word after the sub-verb.
pub fn parse_guard_args(rest: &[String]) -> Result<(GuardSub, Option<String>), String> {
    let command = guard_sub_verb(rest)?;
    let mut chain = None;
    let mut words = rest.iter().skip(1);
    while let Some(word) = words.next() {
        if command != GuardSub::Install || word != "--chain" {
            return Err(format!("unexpected word {word:?} in guard {}", rest[0]));
        }
        let value = words.next().ok_or("--chain needs a value")?;
        if value.is_empty() {
            return Err("--chain needs a non-empty value".to_string());
        }
        if chain.replace(value.clone()).is_some() {
            return Err("--chain is given twice".to_string());
        }
    }
    Ok((command, chain))
}
