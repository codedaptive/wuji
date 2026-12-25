// codechi:test rit
//! moved_since_read_refusal: refused naming the tip the run read and the paths left staged, owned by the zone; next
//! restores the paths from that tip, runs ccwuji folder refresh (moving a named file aside if the refresh refuses on
//! it), then runs ccwuji commit-files again. Each next is compared as a POSIX shell prints it (fill_next_words with
//! shell_word_for for POSIX).

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::moved_since_read_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, Report};

const TIP: &str = "3333333333333333333333333333333333333333";

#[test]
fn the_refusal_names_the_tip_read_and_the_restore_from_it() {
    for (paths, next) in [
        (
            &["src/a.rs"][..],
            "git restore --staged --source=3333333333333333333333333333333333333333 -- src/a.rs, then ccwuji folder \
             refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put it \
             back after), then ccwuji commit-files again",
        ),
        (
            &["src/a.rs", "b/c"],
            "git restore --staged --source=3333333333333333333333333333333333333333 -- src/a.rs b/c, then ccwuji folder \
             refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put it \
             back after), then ccwuji commit-files again",
        ),
        (
            &["src/a b.rs"],
            "git restore --staged --source=3333333333333333333333333333333333333333 -- 'src/a b.rs', then ccwuji \
             folder refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put it \
             back after), then ccwuji commit-files again",
        ),
    ] {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let expected = Report {
            verb: "commit-files".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "zone/core moved since it was read at 3333333333333333333333333333333333333333, so no ref moved"
                    .to_string(),
                "the named paths were left staged as committed onto 3333333333333333333333333333333333333333"
                    .to_string(),
            ],
            owner: Some("zone core".to_string()),
            next: next.to_string(),
            fields: Vec::new(),
        };
        let mut actual = moved_since_read_refusal("core", Path::new("/w/core"), &Oid::parse(TIP).unwrap(), &paths);
        actual.next = fill_next_words(&actual.next, |word| shell_word_for(word, false));
        assert_eq!(actual, expected, "{paths:?}");
    }
}
