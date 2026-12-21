pub(crate) fn trailers(message: &str) -> Vec<(String, String)> {
    let Some((_, block)) = message.trim_end().rsplit_once("\n\n") else { return vec![] };
    let mut result: Vec<(String, String)> = Vec::new();
    for line in block.lines() {
        if line.starts_with([' ', '\t']) {
            let Some((_, value)) = result.last_mut() else { return vec![] };
            value.push(' ');
            value.push_str(line.trim());
            continue;
        }
        let Some((key, value)) = line.split_once(':') else { return vec![] };
        let key = key.trim_end();
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return vec![];
        }
        result.push((key.into(), value.trim().into()));
    }
    result
}
