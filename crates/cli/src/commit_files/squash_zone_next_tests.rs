// codechi:test zit
//! squash_zone_next: the zone one word of the squash next (compared as a POSIX shell prints it: fill_next_words with
//! shell_word_for for POSIX).

use super::squash_zone_next;
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

#[test]
fn squash_zone_next_names_the_zone_as_one_word() {
    let rows = [
        ("cli", "ccwuji squash cli --actor <name> carries it in the zone's next squash"),
        ("my zone", "ccwuji squash 'my zone' --actor <name> carries it in the zone's next squash"),
    ];
    for (zone, next) in rows {
        let printed = fill_next_words(&squash_zone_next(zone), |word| shell_word_for(word, false));
        assert_eq!(printed, next, "{zone}");
    }
}
