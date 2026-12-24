// codechi:test rit
//! zone_resolve_report: a zone folder's resolve answers (SPEC-cli 03, "In a zone folder"): the first run, conflicted
//! again, and the zone moved with its folder brought, refused or failed (06's `zone folder <path> not moved` line).
//! Unit tests: zone_resolve_report is pure.

use std::path::PathBuf;

use gitio::Oid;
use land::{ZoneMove, ZoneReplayPause, ZoneResolved};
use wuji_types::OpenRequest;

use super::{zone_resolve_report, IndexAt, ResolvedFolder};
use crate::report::{ExitCode, OutValue};
use crate::zone_folder_move::{FolderRefusal, ZoneFolderOutcome};
use crate::zone_pause::PausedZone;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddddddddddd";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const FIX: &str = "fix the files, then ccwuji resolve --actor <name>";
const COORDINATOR: Option<&str> = Some("the zone's coordinator");

fn id(text: &str) -> Oid {
    Oid::parse(text).expect("an id")
}

fn paths(texts: &[&str]) -> Vec<PathBuf> {
    texts.iter().map(PathBuf::from).collect()
}

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

/// A row: its name, the answer, the folder's outcome, then the exit, outcome, lines, owner and next expected.
type Row<'a> =
    (&'static str, ZoneResolved, Option<&'a ResolvedFolder>, ExitCode, &'static str, Vec<String>, Option<&'static str>, String);

#[test]
fn zone_resolve_report_answers_each_run_as_03_says() {
    let paused = PausedZone {
        folder: PathBuf::from("/w/zone-b"),
        commit: id(B),
        origin: id(C),
        files: paths(&["src/file", "src/shared"]),
        resolved: paths(&["src/older", "src/shared"]),
        files_written: false,
    };
    let again = ZoneReplayPause {
        zone: "b".to_string(),
        tip: id(A),
        origin: id(C),
        commit: id(D),
        replayed_tip: id(C),
        tree: id(E),
        files: paths(&["src/other"]),
        resolved: paths(&["src/file"]),
        remaining: Vec::new(),
        mapped: Vec::new(),
        deletes: Vec::new(),
        writes: Vec::new(),
    };
    let moved = ZoneResolved::Moved {
        zone_move: ZoneMove::Moved {
            zone: "b".to_string(),
            old: id(A),
            new: id(D),
            rebase: vec![OpenRequest { name: "later".to_string(), base: id(A), tip: id(B) }],
        },
        folder_tree: id(E),
    };
    let folder = PathBuf::from("/w/zone-b");
    let zone_moved = [format!("zone b moved from {A} to {D}"), "request later rebases at its next join".to_string()];
    let on_origin = format!("zone b is on origin {C}; the next after-publish moves it on");
    let with = |middle: &str| vec![zone_moved[0].clone(), zone_moved[1].clone(), middle.to_string(), on_origin.clone()];
    let refused = ResolvedFolder::Ended(ZoneFolderOutcome::Refused {
        folder: folder.clone(),
        why: FolderRefusal::InTheWay(paths(&["src/x"])),
    });
    let brought = ResolvedFolder::Ended(ZoneFolderOutcome::Moved { folder: folder.clone() });
    let failed = ResolvedFolder::Failed {
        folder: folder.clone(),
        why: "git could not move its files and index".to_string(),
        index_at: IndexAt::OldTip,
    };
    let rows: Vec<Row> = vec![
        (
            "first run",
            ZoneResolved::FilesWritten { written: paths(&["src/file"]), skipped: paths(&["src/gone"]), gitlinks: paths(&["lib/sub"]) },
            None,
            ExitCode::Conflict,
            "files-written",
            vec![
                format!("files written: the conflicted versions of commit {B}, markers included; no ref moved"),
                "  src/file".to_string(),
                "skipped (no version in the conflicted tree): src/gone".to_string(),
                "submodule lib/sub: set its commit in the folder, then ccwuji resolve --actor <name>".to_string(),
            ],
            COORDINATOR,
            FIX.to_string(),
        ),
        (
            "conflicted again",
            ZoneResolved::Paused(again),
            None,
            ExitCode::Conflict,
            "conflicted",
            vec![
                format!("conflicted again: replaying {D} onto origin {C} conflicts in these files; the zone did not move:"),
                "  src/other".to_string(),
            ],
            COORDINATOR,
            FIX.to_string(),
        ),
        (
            "moved, folder brought",
            moved.clone(),
            Some(&brought),
            ExitCode::Done,
            "moved",
            with(&format!("brought the zone folder /w/zone-b to {D}")),
            None,
            "ccwuji status".to_string(),
        ),
        (
            "moved, folder refused",
            moved.clone(),
            Some(&refused),
            ExitCode::Refused,
            "folder-not-moved",
            with("zone folder /w/zone-b not moved: local changes are in the way at src/x"),
            COORDINATOR,
            "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, and \
             leave the index as it is; then ccwuji folder refresh /w/zone-b --actor <name> (the resolution stays in \
             zone/b's history, which ends at dddddddddddddddddddddddddddddddddddddddd)"
                .to_string(),
        ),
        (
            "moved, folder failed",
            moved.clone(),
            Some(&failed),
            ExitCode::Failure,
            "folder-failed",
            with(&format!(
                "zone folder /w/zone-b not moved: git could not move its files and index; its index is back at the \
                 zone's old tip {A}"
            )),
            COORDINATOR,
            "git restore --staged --source=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa -- src/file src/shared src/older, \
             then ccwuji folder refresh /w/zone-b --actor <name>"
                .to_string(),
        ),
    ];
    let conflicted_paths = paths(&["src/file", "src/shared", "src/older", "src/shared"]);
    for (name, answer, outcome_of_folder, exit, outcome, lines, owner, next) in rows {
        let report = zone_resolve_report(&paused, "b", &answer, outcome_of_folder, &conflicted_paths);
        assert_eq!(report.verb, "resolve", "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.owner.as_deref(), owner, "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(report.fields[0], ("zone".to_string(), OutValue::Text("b".to_string())), "{name}");
    }
    let report = zone_resolve_report(&paused, "b", &ZoneResolved::Moved {
        zone_move: ZoneMove::Moved { zone: "b".to_string(), old: id(A), new: id(D), rebase: Vec::new() },
        folder_tree: id(E),
    }, Some(&brought), &conflicted_paths);
    assert_eq!(
        report.fields,
        vec![
            ("zone".to_string(), OutValue::Text("b".to_string())),
            ("from".to_string(), OutValue::Text(A.to_string())),
            ("to".to_string(), OutValue::Text(D.to_string())),
            ("rebase".to_string(), OutValue::Texts(strings(&[]))),
        ]
    );
}
