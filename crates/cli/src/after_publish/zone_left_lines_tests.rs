// codechi:test rit
//! zone_left_lines: a conflicted zone's lines with its pause written, its pause refused, or no pause; any other zone
//! move is zone_move_lines alone. Unit tests: pure.

use std::path::PathBuf;

use land::ZoneMove;
use wuji_types::Oid;

use super::{zone_left_lines, ZonePauseOutcome};

const TIP: &str = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";
const COMMIT: &str = "3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn conflicted() -> ZoneMove {
    ZoneMove::Conflicted {
        zone: "land".to_string(),
        tip: oid(TIP),
        commit: oid(COMMIT),
        files: vec![PathBuf::from("Cargo.lock"), PathBuf::from("src/a.rs")],
    }
}

const LEFT: &str = "zone land left in place at 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e: replaying \
                    3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90 onto origin conflicts in:";

/// A case's name, the zone move, the pauses given, the lines expected.
type Row = (&'static str, ZoneMove, Vec<(String, ZonePauseOutcome)>, Vec<&'static str>);

#[test]
fn zone_left_lines_by_pause() {
    let paused = ZonePauseOutcome::Paused { folder: PathBuf::from("/work/zones/land"), commit: oid(COMMIT) };
    let refused = ZonePauseOutcome::NotPaused { why: "the disk is read-only".to_string() };
    let rows: Vec<Row> = vec![
        (
            "paused: the paused line replaces the left-in-place line, then the files",
            conflicted(),
            vec![("land".to_string(), paused.clone())],
            vec![
                "zone land left in place: its replay onto origin conflicted at \
                 3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90; paused in /work/zones/land",
                "Cargo.lock",
                "src/a.rs",
            ],
        ),
        (
            "not paused: the lines as before, then why",
            conflicted(),
            vec![("land".to_string(), refused)],
            vec![LEFT, "Cargo.lock", "src/a.rs", "zone land not paused: the disk is read-only"],
        ),
        (
            "no folder: the lines as before",
            conflicted(),
            vec![("land".to_string(), ZonePauseOutcome::NoFolder)],
            vec![LEFT, "Cargo.lock", "src/a.rs"],
        ),
        (
            "another zone's pause is not this zone's",
            conflicted(),
            vec![("cli".to_string(), paused.clone())],
            vec![LEFT, "Cargo.lock", "src/a.rs"],
        ),
        (
            "a current zone is its own line",
            ZoneMove::Current { zone: "land".to_string(), tip: oid(TIP) },
            vec![("land".to_string(), paused)],
            vec!["zone land already holds origin at 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e; its branch did not move"],
        ),
    ];
    for (case, zone_move, pauses, expected) in rows {
        assert_eq!(zone_left_lines(&zone_move, &pauses), expected, "{case}");
    }
}
