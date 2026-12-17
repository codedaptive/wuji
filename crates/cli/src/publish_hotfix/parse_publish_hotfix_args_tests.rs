// codechi:test zit
//! parse_publish_hotfix_args: the hotfix commit, --no-push and --catch-up in any order, and each word it refuses.

use super::{parse_publish_hotfix_args, PublishHotfixArgs};

/// One row: the words, then the commit, push and catch_up read, or the word the refusal names (None: any refusal).
type Row<'a> = (&'a [&'a str], Result<(&'a str, bool, bool), Option<&'a str>>);

#[test]
fn publish_hotfix_words() {
    let rows: &[Row] = &[
        (&["abc123"], Ok(("abc123", true, false))),
        (&["abc123", "--no-push"], Ok(("abc123", false, false))),
        (&["--no-push", "abc123"], Ok(("abc123", false, false))),
        (&["abc123", "--catch-up"], Ok(("abc123", true, true))),
        (&["--catch-up", "abc123"], Ok(("abc123", true, true))),
        (&["--catch-up", "abc123", "--no-push"], Ok(("abc123", false, true))),
        (&["--no-push", "--catch-up", "abc123"], Ok(("abc123", false, true))),
        (&[], Err(None)),
        (&["--catch-up"], Err(None)),
        (&["abc123", "def456"], Err(Some("def456"))),
        (&["abc123", "--no-push", "--no-push"], Err(Some("--no-push"))),
        (&["abc123", "--catch-up", "--catch-up"], Err(Some("--catch-up is given twice"))),
        (&["abc123", "--push"], Err(Some("--push"))),
    ];
    for (words, expected) in rows {
        let rest = words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        match (parse_publish_hotfix_args(&rest), expected) {
            (Ok(actual), Ok((commit, push, catch_up))) => assert_eq!(actual, PublishHotfixArgs {
                commit: commit.to_string(), push: *push, catch_up: *catch_up,
            }, "{words:?}"),
            (Err(reason), Err(Some(word))) => assert!(reason.contains(*word), "{words:?}: {reason}"),
            (Err(_), Err(None)) => (),
            (actual, expected) => panic!("{words:?}: got {actual:?}, expected {expected:?}"),
        }
    }
}
