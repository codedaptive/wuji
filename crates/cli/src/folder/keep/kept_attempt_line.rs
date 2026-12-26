pub(crate) fn kept_attempt_line(k: u32, old: &str, new: &str, finished: bool) -> String {
    if finished {
        format!("attempt {k} was kept before: the request branch had moved from {old} to {new}")
    } else {
        format!("kept attempt {k}: the request branch moved from {old} to {new}; the attempt folders are removed")
    }
}
