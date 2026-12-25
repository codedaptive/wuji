// codechi:test rit
//! zone_off_tip_refusal: AtTip is not refused; From is refused naming the commit the folder stands on, with a refresh
//! as the next step; NoMatch is refused as a folder whose commit cannot be told, with a git diff against the zone
//! branch and then unstaging as the next step. Each next is compared as a POSIX shell prints it (fill_next_words with
//! shell_word_for for POSIX); the line shows the folder and the zone raw.

use std::path::Path;

use wuji_types::Oid;

use super::zone_off_tip_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};
use verbs::zone_folder_move::ZoneOld;

const TIP: &str = "1111111111111111111111111111111111111111";
const OLD: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn refused(zone: &str, first: &str, next: &str) -> Option<Report> {
    Some(Report {
        verb: "commit-files".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![first.to_string(), "nothing was written and no ref moved".to_string()],
        owner: Some(format!("zone {zone}")),
        next: next.to_string(),
        fields: vec![
            ("zone".to_string(), OutValue::Text(zone.to_string())),
            ("tip".to_string(), OutValue::Text(TIP.to_string())),
        ],
    })
}

#[test]
fn only_a_folder_at_the_tip_is_let_through() {
    for (zone, folder, old, expected) in [
        ("core", "/w/core", ZoneOld::AtTip, None),
        (
            "core",
            "/w/core",
            ZoneOld::From(oid(OLD)),
            refused(
                "core",
                "the zone folder /w/core stands on 2222222222222222222222222222222222222222, not on zone/core's tip \
                 1111111111111111111111111111111111111111",
                "ccwuji folder refresh /w/core --actor <name>, then ccwuji commit-files again",
            ),
        ),
        (
            "core",
            "/w/core",
            ZoneOld::NoMatch,
            refused(
                "core",
                "the zone folder /w/core's index holds staged changes at no commit zone/core has held, so the commit \
                 it stands on cannot be told",
                "git diff zone/core -- <path>... shows what the commit would change on the tip; if that is only \
                 your change, git restore --staged -- <path>... and run ccwuji commit-files again",
            ),
        ),
        (
            "core",
            "/w/a b",
            ZoneOld::From(oid(OLD)),
            refused(
                "core",
                "the zone folder /w/a b stands on 2222222222222222222222222222222222222222, not on zone/core's tip \
                 1111111111111111111111111111111111111111",
                "ccwuji folder refresh '/w/a b' --actor <name>, then ccwuji commit-files again",
            ),
        ),
        (
            "a b",
            "/w/core",
            ZoneOld::NoMatch,
            refused(
                "a b",
                "the zone folder /w/core's index holds staged changes at no commit zone/a b has held, so the commit \
                 it stands on cannot be told",
                "git diff 'zone/a b' -- <path>... shows what the commit would change on the tip; if that is only \
                 your change, git restore --staged -- <path>... and run ccwuji commit-files again",
            ),
        ),
    ] {
        let printed = zone_off_tip_refusal(zone, Path::new(folder), &oid(TIP), &old).map(|mut report| {
            report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
            report
        });
        assert_eq!(printed, expected, "{zone} {folder} {old:?}");
    }
}
