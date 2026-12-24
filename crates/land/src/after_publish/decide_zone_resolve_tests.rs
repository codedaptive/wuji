// codechi:test zut
//! decide_zone_resolve: one row per rule and per precedence between rules, each with the marker read's answer and
//! whether it may be called. A row whose rule comes before the marker check scripts the read to fail, so a call to it
//! would turn the expected step into that error.

use super::{decide_zone_resolve, ZoneReplayPause, ZoneReplayState, ZoneResolveStep};
use wuji_types::Oid;
use wuji_types::MarkedFile;
use std::cell::Cell;
use std::path::PathBuf;

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

/// A state paused at tip `1`, its conflicted tree `3` and files a.txt and b.txt.
fn state(files_written: bool, saved: Option<(char, char)>) -> ZoneReplayState {
    ZoneReplayState {
        pause: ZoneReplayPause {
            zone: "c".to_string(),
            tip: oid('1'),
            origin: oid('2'),
            commit: oid('4'),
            replayed_tip: oid('2'),
            tree: oid('3'),
            files: vec![PathBuf::from("a.txt"), PathBuf::from("b.txt")],
            resolved: vec![],
            remaining: vec![],
            mapped: vec![],
            deletes: vec![],
            writes: vec![],
        },
        files_written,
        new_tip: saved.map(|(new_tip, _)| oid(new_tip)),
        folder_tree: saved.map(|(_, folder_tree)| oid(folder_tree)),
    }
}

/// A marker read that fails: a row expecting a step proves the read was not called.
fn never() -> Result<Vec<MarkedFile>, &'static str> {
    Err("marker read")
}

fn marked(path: &str, lines: &[usize]) -> MarkedFile {
    MarkedFile { path: PathBuf::from(path), lines: lines.to_vec() }
}

type Row = (&'static str, Option<ZoneReplayState>, Option<Oid>, Result<Vec<MarkedFile>, &'static str>, bool, Result<ZoneResolveStep, &'static str>);

#[test]
fn each_rule_in_order_and_the_markers_read_only_at_the_marker_rule() {
    let caller_tree = oid('9');
    let rows: Vec<Row> = vec![
        ("no state", None, Some(oid('1')), never(),false, Ok(ZoneResolveStep::NothingToResolve)),
        (
            "zone at the saved new tip finishes, before the stale rule",
            Some(state(true, Some(('5', '6')))),
            Some(oid('5')),
            never(),
            false,
            Ok(ZoneResolveStep::Finish { new_tip: oid('5'), folder_tree: oid('6') }),
        ),
        (
            "zone elsewhere with a saved new tip is stale",
            Some(state(true, Some(('5', '6')))),
            Some(oid('7')),
            never(),
            false,
            Ok(ZoneResolveStep::Stale { expected: oid('1'), actual: Some(oid('7')) }),
        ),
        (
            "zone gone is stale with no actual",
            Some(state(true, None)),
            None,
            never(),
            false,
            Ok(ZoneResolveStep::Stale { expected: oid('1'), actual: None }),
        ),
        (
            "zone elsewhere is stale before files are written",
            Some(state(false, None)),
            Some(oid('7')),
            never(),
            false,
            Ok(ZoneResolveStep::Stale { expected: oid('1'), actual: Some(oid('7')) }),
        ),
        (
            "zone at the tip with a saved new tip applies",
            Some(state(true, Some(('5', '6')))),
            Some(oid('1')),
            never(),
            false,
            Ok(ZoneResolveStep::Apply { new_tip: oid('5'), folder_tree: oid('6') }),
        ),
        (
            "files not written writes the pause's tree and files without reading markers",
            Some(state(false, None)),
            Some(oid('1')),
            never(),
            false,
            Ok(ZoneResolveStep::WriteFiles {
                tree: oid('3'),
                files: vec![PathBuf::from("a.txt"), PathBuf::from("b.txt")],
            }),
        ),
        (
            "marked files are still marked, only those, in order",
            Some(state(true, None)),
            Some(oid('1')),
            Ok(vec![marked("a.txt", &[2, 4]), marked("m.txt", &[]), marked("b.txt", &[7])]),
            true,
            Ok(ZoneResolveStep::StillMarked(vec![marked("a.txt", &[2, 4]), marked("b.txt", &[7])])),
        ),
        (
            "no marks left continues with the caller's tree",
            Some(state(true, None)),
            Some(oid('1')),
            Ok(vec![marked("a.txt", &[]), marked("b.txt", &[])]),
            true,
            Ok(ZoneResolveStep::Continue { tree: oid('9') }),
        ),
        ("a marker read that fails is the error", Some(state(true, None)), Some(oid('1')), never(),true, Err("marker read")),
    ];
    for (name, state, zone_now, marks, read, expected) in rows {
        let calls = Cell::new(0);
        let read_marked = || {
            calls.set(calls.get() + 1);
            marks
        };
        let step = decide_zone_resolve(state.as_ref(), zone_now.as_ref(), read_marked, &caller_tree);
        assert_eq!(step, expected, "{name}");
        assert_eq!(calls.get(), usize::from(read), "{name}: marker reads");
    }
}
