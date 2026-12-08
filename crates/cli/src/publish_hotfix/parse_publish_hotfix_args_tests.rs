//! parse_publish_hotfix_args: the hotfix commit and --no-push in any order, and each word it refuses.

use super::{parse_publish_hotfix_args, PublishHotfixArgs};

/// One row: the words, then the commit and push read, or the word the refusal names (None: any refusal).
type Row<'a> = (&'a [&'a str], Result<(&'a str, bool), Option<&'a str>>);

#[test]
fn publish_hotfix_words() {
    let rows: &[Row] = &[
        (&["abc123"], Ok(("abc123", true))),
        (&["abc123", "--no-push"], Ok(("abc123", false))),
        (&["--no-push", "abc123"], Ok(("abc123", false))),
        (&[], Err(None)),
        (&["abc123", "def456"], Err(Some("def456"))),
        (&["abc123", "--no-push", "--no-push"], Err(Some("--no-push"))),
        (&["abc123", "--push"], Err(Some("--push"))),
    ];
    for (words, expected) in rows {
        let rest = words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        match (parse_publish_hotfix_args(&rest), expected) {
            (Ok(actual), Ok((commit, push))) => assert_eq!(actual, PublishHotfixArgs {
                commit: commit.to_string(), push: *push,
            }, "{words:?}"),
            (Err(reason), Err(Some(word))) => assert!(reason.contains(*word), "{words:?}: {reason}"),
            (Err(_), Err(None)) => (),
            (actual, expected) => panic!("{words:?}: got {actual:?}, expected {expected:?}"),
        }
    }
}
