use crate::wildmatch;
use std::path::Path;

pub fn refusing_pattern<'a>(refuse: &'a [String], path: &Path) -> Option<&'a str> {
    let text = path.as_os_str().as_encoded_bytes();
    refuse.iter().rev().find_map(|pattern| match pattern.strip_prefix('!') {
        Some(negated) => wildmatch(negated.as_bytes(), text, true).then_some(None),
        None => wildmatch(pattern.as_bytes(), text, true).then_some(Some(pattern.as_str())),
    })
    .flatten()
}
