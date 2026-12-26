//! The positional words of a `ccwuji folder` sub-verb, exactly as many as it names.

/// `sub`'s positional words, exactly as many as `names`; an empty or dashed word, a word too many or a missing one
/// is refused.
pub(crate) fn folder_positional<'a, const N: usize>(
    sub: &str,
    names: [&str; N],
    words: &'a [String],
) -> Result<[&'a str; N], String> {
    if let Some(word) = words.iter().find(|word| word.is_empty() || word.starts_with('-')) {
        return Err(format!("unknown folder {sub} argument {word:?}"));
    }
    if let Some(extra) = words.get(N) {
        return Err(format!("unexpected word {extra:?} in folder {sub}"));
    }
    let found: Vec<&str> = words.iter().map(String::as_str).collect();
    found.try_into().map_err(|_| format!("folder {sub} needs {}", names.join(" ")))
}
