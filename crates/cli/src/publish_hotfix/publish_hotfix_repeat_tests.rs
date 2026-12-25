// codechi:test zit
//! publish_hotfix_repeat: the commit as given one word of the repeat, --no-push when the run does not push (compared
//! as a POSIX shell prints it: fill_next_words with shell_word_for for POSIX).

use super::publish_hotfix_repeat;
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

#[test]
fn publish_hotfix_repeat_names_the_commit_as_one_word() {
    let rows = [
        ("v1.2", true, "ccwuji publish-hotfix v1.2 --actor <name>"),
        ("v1.2", false, "ccwuji publish-hotfix v1.2 --no-push --actor <name>"),
        ("my fix", true, "ccwuji publish-hotfix 'my fix' --actor <name>"),
    ];
    for (commit, push, repeat) in rows {
        let printed = fill_next_words(&publish_hotfix_repeat(commit, push), |word| shell_word_for(word, false));
        assert_eq!(printed, repeat, "{commit} push={push}");
    }
}
