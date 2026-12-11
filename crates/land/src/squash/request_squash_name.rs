use super::WUJI_SQUASH_REQUEST_KEY;

pub(crate) fn request_squash_name(message: &str) -> Option<String> {
    let lines: Vec<&str> = message.lines().collect();
    let paragraphs: Vec<&[&str]> =
        lines.split(|line| line.trim_end().is_empty()).filter(|paragraph| !paragraph.is_empty()).collect();
    if paragraphs.len() < 2 {
        return None;
    }
    paragraphs
        .last()?
        .iter()
        .rev()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case(WUJI_SQUASH_REQUEST_KEY))
        .map(|(_, value)| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
