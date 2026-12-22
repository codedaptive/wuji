// codechi:test zit
//! resolve_in_next: the next step that cds to a paused zone's folder and resolves there, with the --actor placeholder
//! resolve requires there (SPEC-cli 01 Output "a step that runs in another folder is reached by cd", 03 "In a zone
//! folder").
//! The next is compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX).
//! Unit tests: resolve_in_next is pure.

use std::path::Path;

use super::resolve_in_next;
use crate::report::{fill_next_words, shell_word_for};

#[test]
fn resolve_in_next_cds_to_the_folder_and_names_the_actor() {
    let rows = [
        (Path::new("/w/zone-a"), "cd /w/zone-a, then ccwuji resolve --actor <name>"),
        (Path::new("/w/zone a"), "cd '/w/zone a', then ccwuji resolve --actor <name>"),
    ];
    for (folder, expected) in rows {
        let printed = fill_next_words(&resolve_in_next(folder), |word| shell_word_for(word, false));
        assert_eq!(printed, expected, "{}", folder.display());
    }
}
