use std::path::Path;

pub(crate) fn attempts_remain_text(path: &Path, attempts: &[String]) -> String {
    format!(
        "{} was not removed: attempts of its request remain: {}; nothing changed; next step: have the harness keep \
         one attempt or drop them all; an attempt folder that lost its branch is re-made from its snapshot when the \
         harness keeps or drops, and one with no snapshot: copy out anything wanted and remove it by hand",
        path.display(),
        attempts.join(", ")
    )
}
