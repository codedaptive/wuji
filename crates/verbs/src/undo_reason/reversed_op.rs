pub fn reversed_op(reason: &str) -> Option<(String, String)> {
    let (kind, op_id) = reason.strip_prefix("undo of ")?.split_once(" op ")?;
    let word = |part: &str| !part.is_empty() && !part.contains(char::is_whitespace);
    (word(kind) && word(op_id)).then(|| (kind.to_string(), op_id.to_string()))
}
