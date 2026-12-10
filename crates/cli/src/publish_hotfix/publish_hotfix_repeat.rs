//! publish_hotfix_repeat: the publish-hotfix command a refused integration folder move's next ends with.

use crate::report::next_word;

/// `ccwuji publish-hotfix <commit>[ --no-push] --actor <name>`, `--no-push` when `push` is false, the commit as it
/// was given going in as a fill-in word (report::next_word), so the printed next shows it as one shell word and
/// --json shows it raw.
pub(crate) fn publish_hotfix_repeat(commit: &str, push: bool) -> String {
    let no_push = if push { "" } else { " --no-push" };
    format!("ccwuji publish-hotfix {}{no_push} --actor <name>", next_word(commit))
}
