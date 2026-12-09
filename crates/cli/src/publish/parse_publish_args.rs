//! `ccwuji publish`'s words: --no-push and --catch-up, each at most once, nothing else.

use super::PublishWords;

/// Reads `rest`. With no words it pushes and does not catch up; --no-push makes it not push, --catch-up makes it catch
/// up a remote behind the local origin branch. Both together are accepted: push off never reads the remote, so
/// --catch-up has nothing to change there. The first failure in line order is the reason returned: a word given
/// twice, or any other word, named.
pub fn parse_publish_args(rest: &[String]) -> Result<PublishWords, String> {
    let mut words = PublishWords { push: true, catch_up: false };
    for word in rest {
        match word.as_str() {
            "--no-push" if !words.push => return Err("--no-push is given twice".to_string()),
            "--no-push" => words.push = false,
            "--catch-up" if words.catch_up => return Err("--catch-up is given twice".to_string()),
            "--catch-up" => words.catch_up = true,
            other => return Err(format!("unexpected word {other:?}")),
        }
    }
    Ok(words)
}
