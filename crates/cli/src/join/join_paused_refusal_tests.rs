// codechi:test rit
//! join_paused_refusal: no pause goes on; a pause is exit 3 zone-paused with the save's moved line first, the
//! paused line, nothing joined, owner the zone's coordinator and next cd to the zone folder, resolve, cd back to the
//! request folder, then join (SPEC-cli 03 join item 2), each folder one shell word as printed; a pause that cannot be
//! read is exit 5 with the moved line first.
//! Unit tests: join_paused_refusal is pure.

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use super::join_paused_refusal::join_paused_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};
use verbs::zone_pause::PausedZone;

const MOVED: &str = "refs/heads/req/a/r1 moved as the work was saved first";
const PAUSED: &str = "zone a is paused in /w/zone-a: after-publish left its replay onto origin conflicted";
const UNREADABLE: &str = "the zone replay pause /g/wuji-zone-replay.json cannot be read: it is not an object";

/// A join report with these lines; the refusal's owner, next and paused_folder member when `paused`.
fn report(exit: ExitCode, outcome: &str, lines: &[&str], paused: bool) -> Report {
    Report {
        verb: "join".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: paused.then(|| "the zone's coordinator".to_string()),
        next: if paused {
            "cd /w/zone-a, then ccwuji resolve --actor <name>, then cd /w/req-1, then ccwuji join"
        } else {
            "repeat the same command"
        }
        .to_string(),
        fields: if paused {
            vec![("paused_folder".to_string(), OutValue::Text("/w/zone-a".to_string()))]
        } else {
            Vec::new()
        },
    }
}

/// A pause of zone a in `folder`.
fn pause_in(folder: &str) -> PausedZone {
    let id = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").expect("an id");
    PausedZone {
        folder: PathBuf::from(folder),
        commit: id.clone(),
        origin: id,
        files: vec![PathBuf::from("src/a.rs")],
        resolved: Vec::new(),
        files_written: false,
    }
}

#[test]
fn join_paused_refusal_refuses_a_paused_zone_after_the_save() {
    let pause = pause_in("/w/zone-a");
    let rows = vec![
        ("not paused", Ok(None), Some(MOVED), Ok(())),
        (
            "paused, the work saved",
            Ok(Some(pause.clone())),
            Some(MOVED),
            Err(report(ExitCode::Refused, "zone-paused", &[MOVED, PAUSED, "nothing was joined"], true)),
        ),
        (
            "paused, nothing saved",
            Ok(Some(pause)),
            None,
            Err(report(ExitCode::Refused, "zone-paused", &[PAUSED, "nothing was joined"], true)),
        ),
        (
            "pause unreadable",
            Err(UNREADABLE.to_string()),
            Some(MOVED),
            Err(report(ExitCode::Failure, "failed", &[MOVED, UNREADABLE], false)),
        ),
    ];
    for (name, found, moved, expected) in rows {
        assert_eq!(join_paused_refusal(found, "a", Path::new("/w/req-1"), moved), expected, "{name}");
    }
}

#[test]
fn join_paused_refusal_prints_each_folder_of_its_next_as_one_shell_word() {
    let refused = join_paused_refusal(Ok(Some(pause_in("/w/zone a"))), "a", Path::new("/w/req 1"), None)
        .expect_err("a pause refuses");
    assert_eq!(
        fill_next_words(&refused.next, |word| shell_word_for(word, false)),
        "cd '/w/zone a', then ccwuji resolve --actor <name>, then cd '/w/req 1', then ccwuji join"
    );
}
