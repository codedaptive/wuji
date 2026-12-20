pub(crate) fn strip_verbatim(text: &str) -> Option<String> {
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        return Some(format!(r"\\{unc}"));
    }
    let rest = text.strip_prefix(r"\\?\")?;
    match rest.as_bytes() {
        [letter, b':', tail @ ..] if letter.is_ascii_alphabetic() && matches!(tail.first(), None | Some(b'\\')) => {
            Some(rest.to_string())
        }
        _ => None,
    }
}
