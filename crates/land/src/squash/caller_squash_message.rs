use crate::squash::{squash_message, SquashRequest};

pub(crate) fn caller_squash_message(
    zone: &str,
    requests: &[SquashRequest],
    caller: Option<&str>,
    caller_trailers: &[(String, String)],
) -> String {
    let Some((body, paragraph)) = caller.filter(|_| !caller_trailers.is_empty()).and_then(last_paragraph) else {
        return squash_message(zone, requests, caller);
    };
    let mut stayed = Vec::new();
    let mut moved = Vec::new();
    let mut reserved = false;
    for line in paragraph.lines() {
        if !line.starts_with([' ', '\t']) {
            reserved = line.split_once(':').is_some_and(|(key, _)| {
                let key = key.trim().to_ascii_lowercase();
                key.starts_with("wuji-") || key.starts_with("mortar-")
            });
        }
        if reserved {
            stayed.push(line);
        } else {
            moved.push(line);
        }
    }
    if moved.is_empty() {
        return squash_message(zone, requests, caller);
    }
    let mut head = body.to_owned();
    if !stayed.is_empty() {
        head.push_str("\n\n");
        head.push_str(&stayed.join("\n"));
    }
    format!("{}\n{}\n", squash_message(zone, requests, Some(&head)), moved.join("\n"))
}

fn last_paragraph(text: &str) -> Option<(&str, &str)> {
    let text = text.trim();
    let mut lines = text.split_inclusive('\n').rev().peekable();
    let mut start = text.len();
    while let Some(line) = lines.next_if(|line| !line.trim_end().is_empty()) {
        start -= line.len();
    }
    let mut end = start;
    while let Some(blank) = lines.next_if(|line| line.trim_end().is_empty()) {
        end -= blank.len();
    }
    (end < start).then(|| (text[..end].trim_end_matches(['\r', '\n']), &text[start..]))
}
