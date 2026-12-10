//! resolve_in_next: the next step naming resolve in a paused zone's folder, with the --actor placeholder resolve
//! requires there (SPEC-cli 01 Output, 03 "In a zone folder").
//! The next is compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX).
//! Unit tests: resolve_in_next is pure.

use std::path::Path;

use super::resolve_in_next;
use crate::report::{fill_next_words, shell_word_for};

#[test]
fn resolve_in_next_names_the_actor_and_folder() {
    let rows = [
        (Path::new("/w/zone-a"), "ccwuji resolve --actor <name> in /w/zone-a"),
        (Path::new("/w/zone a"), "ccwuji resolve --actor <name> in '/w/zone a'"),
    ];
    for (folder, expected) in rows {
        let printed = fill_next_words(&resolve_in_next(folder), |word| shell_word_for(word, false));
        assert_eq!(printed, expected, "{}", folder.display());
    }
}
