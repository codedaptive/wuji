//! join_paused_refusal: no pause goes on; a pause is exit 3 zone-paused with the save's moved line first, the
//! paused line, nothing joined, owner the zone's coordinator and next resolve in the folder, then join (SPEC-cli 03
//! join item 2); a pause that cannot be read is exit 5 with the moved line first.
//! Unit tests: join_paused_refusal is pure.

use std::path::PathBuf;

use gitio::Oid;

use super::join_paused_refusal;
use crate::report::{ExitCode, OutValue, Report};
use crate::zone_pause::PausedZone;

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
        next: if paused { "ccwuji resolve --actor <name> in /w/zone-a, then ccwuji join" } else { "repeat the same command" }
            .to_string(),
        fields: if paused {
            vec![("paused_folder".to_string(), OutValue::Text("/w/zone-a".to_string()))]
        } else {
            Vec::new()
        },
    }
}

#[test]
fn join_paused_refusal_refuses_a_paused_zone_after_the_save() {
    let id = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").expect("an id");
    let pause = PausedZone {
        folder: PathBuf::from("/w/zone-a"),
        commit: id.clone(),
        origin: id,
        files: vec![PathBuf::from("src/a.rs")],
        resolved: Vec::new(),
        files_written: false,
    };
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
        assert_eq!(join_paused_refusal(found, "a", moved), expected, "{name}");
    }
}
