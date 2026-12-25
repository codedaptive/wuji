// codechi:test rit
//! stopped_run_refusal: refused naming the commit the paths were staged on and the tip, owned by the zone; next
//! restores the paths from that commit, refreshes the folder, then runs ccwuji commit-files again. Each next is compared
//! as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX).

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::stopped_run_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

const STAGED_ON: &str = "1111111111111111111111111111111111111111";
const TIP: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn the_refusal_names_the_old_commit_the_tip_and_the_restore() {
    for (paths, next) in [
        (
            &["src/a.rs"][..],
            "git restore --staged --source=1111111111111111111111111111111111111111 -- src/a.rs, then ccwuji folder \
             refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put \
             it back after), then ccwuji commit-files again",
        ),
        (
            &["src/a.rs", "b/c"],
            "git restore --staged --source=1111111111111111111111111111111111111111 -- src/a.rs b/c, then ccwuji folder \
             refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put \
             it back after), then ccwuji commit-files again",
        ),
        (
            &["src/a b.rs"],
            "git restore --staged --source=1111111111111111111111111111111111111111 -- 'src/a b.rs', then ccwuji \
             folder refresh /w/core --actor <name> (if the refresh refuses on a path, move that file aside and put \
             it back after), then ccwuji commit-files again",
        ),
    ] {
        let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let expected = Report {
            verb: "commit-files".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "a stopped ccwuji commit-files left the named paths staged on 1111111111111111111111111111111111111111; \
                 zone/core has moved to 2222222222222222222222222222222222222222 since"
                    .to_string(),
                "nothing was written and no ref moved".to_string(),
            ],
            owner: Some("zone core".to_string()),
            next: next.to_string(),
            fields: vec![
                ("zone".to_string(), OutValue::Text("core".to_string())),
                ("tip".to_string(), OutValue::Text(TIP.to_string())),
            ],
        };
        let mut actual = stopped_run_refusal("core", Path::new("/w/core"), &oid(STAGED_ON), &oid(TIP), &paths);
        actual.next = fill_next_words(&actual.next, |word| shell_word_for(word, false));
        assert_eq!(actual, expected, "{paths:?}");
    }
}
