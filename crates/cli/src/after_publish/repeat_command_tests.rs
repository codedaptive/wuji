// codechi:test zit
//! repeat_command: the same zones, published first (none after a hotfix) and each --move in order, with --actor
//! <name>. A zone that needs quoting is compared as a POSIX shell prints it (fill_next_words with shell_word_for for
//! POSIX).

use super::repeat_command;
use crate::after_publish::AfterPublishArgs;
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

fn args(published: Option<&str>, moves: &[&str]) -> AfterPublishArgs {
    AfterPublishArgs {
        published: published.map(ToString::to_string),
        moves: moves.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn no_moves_names_the_published_zone_only() {
    assert_eq!(repeat_command(&args(Some("cli"), &[])), "ccwuji after-publish cli --actor <name>");
}

#[test]
fn one_move_follows_the_published_zone() {
    assert_eq!(repeat_command(&args(Some("cli"), &["land"])), "ccwuji after-publish cli --move land --actor <name>");
}

#[test]
fn two_moves_keep_their_order() {
    assert_eq!(
        repeat_command(&args(Some("land"), &["join", "cli"])),
        "ccwuji after-publish land --move join --move cli --actor <name>"
    );
}

#[test]
fn after_a_hotfix_the_moves_stand_alone() {
    assert_eq!(
        repeat_command(&args(None, &["join", "cli"])),
        "ccwuji after-publish --move join --move cli --actor <name>"
    );
}

#[test]
fn a_zone_that_needs_quoting_is_one_word() {
    let command = repeat_command(&args(Some("a b"), &["c d"]));
    assert_eq!(
        fill_next_words(&command, |word| shell_word_for(word, false)),
        "ccwuji after-publish 'a b' --move 'c d' --actor <name>"
    );
}
