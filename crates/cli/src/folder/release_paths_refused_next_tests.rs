// codechi:test zit
//! release_paths_refused_next: the folder one word of the release repeat after refused paths (compared as a POSIX
//! shell prints it: fill_next_words with shell_word_for for POSIX).

use std::path::Path;

use super::release_paths_refused_next;
use crate::report::shell_word_for;
use verbs::report::fill_next_words;

#[test]
fn release_paths_refused_next_names_the_folder_as_one_word() {
    let rows = [
        (
            "/w/task",
            "have the request's agent save those paths or take them out, then ccwuji folder release /w/task --actor \
             <name>",
        ),
        (
            "/w/my task",
            "have the request's agent save those paths or take them out, then ccwuji folder release '/w/my task' \
             --actor <name>",
        ),
    ];
    for (folder, next) in rows {
        let next_got = release_paths_refused_next(Path::new(folder));
        let printed = fill_next_words(&next_got, |word| shell_word_for(word, false));
        assert_eq!(printed, next, "{folder}");
    }
}
