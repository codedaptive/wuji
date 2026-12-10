//! attempt_next: the next of a request verb refused in an attempt folder.

/// "keep or drop the attempts, then ccwuji absorb in the request's folder" for verb "absorb", and "keep or drop the
/// attempts, then ccwuji join in the request's folder" for any other verb. An absorb is run again once the attempts
/// are settled; join and resolve both go on with a join.
pub(crate) fn attempt_next(verb: &str) -> String {
    format!(
        "keep or drop the attempts, then ccwuji {} in the request's folder",
        if verb == "absorb" { "absorb" } else { "join" }
    )
}
