//! `ccwuji publish-hotfix`'s words: the hotfix commit and --no-push at most once, in any order.

use super::PublishHotfixArgs;

/// Reads `rest`: exactly one plain word, the commit, and --no-push at most once (push off), in any order. The first
/// failure in line order is the reason returned: a second --no-push, any other dashed word, or a second plain word,
/// each named; then no commit.
pub fn parse_publish_hotfix_args(rest: &[String]) -> Result<PublishHotfixArgs, String> {
    let mut commit: Option<&String> = None;
    let mut push = true;
    for word in rest {
        match word.as_str() {
            "--no-push" if !push => return Err("--no-push is given twice".to_string()),
            "--no-push" => push = false,
            dashed if dashed.starts_with('-') => return Err(format!("unexpected word {dashed:?}")),
            plain if commit.is_some() => return Err(format!("unexpected word {plain:?} after the commit")),
            _ => commit = Some(word),
        }
    }
    match commit {
        Some(commit) => Ok(PublishHotfixArgs { commit: commit.clone(), push }),
        None => Err("publish-hotfix needs the hotfix commit".to_string()),
    }
}
