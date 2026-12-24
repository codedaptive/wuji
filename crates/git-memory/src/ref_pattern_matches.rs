pub(crate) fn ref_pattern_matches(pattern: &str, refname: &str) -> bool {
    wildmatch(format!("*/{pattern}").as_bytes(), format!("/{refname}").as_bytes())
}

fn wildmatch(pattern: &[u8], text: &[u8]) -> bool {
    match pattern.first() {
        None => return text.is_empty(),
        Some(b'*') => return (0..=text.len()).any(|at| wildmatch(&pattern[1..], &text[at..])),
        Some(_) => {}
    }
    let Some((&byte, text)) = text.split_first() else {
        return false;
    };
    let step = match pattern[0] {
        b'?' => Some((true, &pattern[1..])),
        b'[' => class(&pattern[1..], byte),
        _ => literal(pattern).map(|(wanted, rest)| (wanted == byte, rest)),
    };
    step.is_some_and(|(matched, rest)| matched && wildmatch(rest, text))
}

fn literal(pattern: &[u8]) -> Option<(u8, &[u8])> {
    let (&byte, rest) = pattern.strip_prefix(b"\\").unwrap_or(pattern).split_first()?;
    Some((byte, rest))
}

fn class(pattern: &[u8], byte: u8) -> Option<(bool, &[u8])> {
    let mut rest = pattern.strip_prefix(b"!").or_else(|| pattern.strip_prefix(b"^")).unwrap_or(pattern);
    let negated = rest.len() != pattern.len();
    let (mut matched, mut first, mut low) = (false, true, None);
    loop {
        if let (false, Some(after)) = (first, rest.strip_prefix(b"]")) {
            return Some((matched != negated, after));
        }
        first = false;
        low = match (low, rest) {
            (Some(from), [b'-', end @ ..]) if !end.is_empty() && end[0] != b']' => {
                let (to, after) = literal(end)?;
                matched |= (from..=to).contains(&byte);
                rest = after;
                None
            }
            _ => {
                let (member, after) = literal(rest)?;
                matched |= member == byte;
                rest = after;
                Some(member)
            }
        };
    }
}
