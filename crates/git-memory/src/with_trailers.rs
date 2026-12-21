use crate::trailers::trailers;

pub(crate) fn with_trailers(message: &str, additions: &[(String, String)]) -> String {
    if additions.is_empty() {
        return message.into();
    }
    let existing = trailers(message);
    let mut result = message.trim_end_matches('\n').to_owned();
    result.push_str(if existing.is_empty() { "\n\n" } else { "\n" });
    let mut last = existing.last();
    for pair in additions {
        if Some(pair) != last {
            result.push_str(&format!("{}: {}\n", pair.0, pair.1));
            last = Some(pair);
        }
    }
    result
}
