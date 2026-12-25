// codechi:test rit
//! restore_report: what a done, repeated and failed restore say, with the folders moved, already in place, left
//! alone because their ref has moved on since the record's op, and the zone folders followed to the restored value.

use std::path::PathBuf;

use wuji_types::{ApplyOutcome, Oid, OpPhase, OpRecord, OpResult, RefMove};

use super::restore_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};
use verbs::zone_folder_move::{FolderRefusal, FollowedFolder, ZoneFolderOutcome};

fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).expect("a valid oid")
}

fn record(phase: OpPhase, moves: Vec<RefMove>, result: Option<OpResult>) -> OpRecord {
    OpRecord {
        op_id: "op-new".to_string(),
        key: "restore-1".to_string(),
        kind: "restore".to_string(),
        actor: "harness-1".to_string(),
        reason: "ccwuji restore op-1".to_string(),
        at: 7,
        phase,
        moves,
        result,
    }
}

fn two_moves() -> Vec<RefMove> {
    vec![
        RefMove { refname: "refs/heads/req/core/a".to_string(), old: Some(oid('b')), new: oid('c') },
        RefMove { refname: "refs/wuji/snap/core/a".to_string(), old: None, new: oid('0') },
    ]
}

fn zone(outcome: ZoneFolderOutcome) -> (String, Result<FollowedFolder, String>) {
    ("core".to_string(), Ok(FollowedFolder::Brought(outcome)))
}

fn in_the_way() -> ZoneFolderOutcome {
    ZoneFolderOutcome::Refused { folder: PathBuf::from("/w/core"), why: FolderRefusal::InTheWay(vec!["src/f".into()]) }
}

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(items.iter().map(ToString::to_string).collect())
}

const MOVE_A: &str =
    "refs/heads/req/core/a bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb -> cccccccccccccccccccccccccccccccccccccccc";
const MOVE_SNAP: &str = "refs/wuji/snap/core/a absent -> deleted";

#[test]
fn a_done_restore_lists_moves_folders_and_the_zone_folder_moved() {
    let outcome = ApplyOutcome::Done(record(OpPhase::Done, two_moves(), Some(OpResult::Moved)));
    let report = restore_report(
        &outcome,
        "op-1",
        &[PathBuf::from("/w/a")],
        &[PathBuf::from("/w/b")],
        &[PathBuf::from("/w/c")],
        &[zone(ZoneFolderOutcome::Moved { folder: PathBuf::from("/w/core") }), zone(ZoneFolderOutcome::NoFolder)],
    );
    assert_eq!(
        report,
        Report {
            verb: "restore".to_string(),
            exit: ExitCode::Done,
            outcome: "restored".to_string(),
            lines: vec![
                MOVE_A.to_string(),
                MOVE_SNAP.to_string(),
                "moved the folder /w/a to its ref's restored value".to_string(),
                "the folder /w/b already stands at its ref's restored value".to_string(),
                "the folder /w/c stays: its ref has moved on since op op-new".to_string(),
                "moved the zone folder /w/core to its ref's restored value".to_string(),
            ],
            owner: None,
            next: "ccwuji log --key restore-1".to_string(),
            fields: vec![
                ("op_id".to_string(), OutValue::Text("op-1".to_string())),
                ("key".to_string(), OutValue::Text("restore-1".to_string())),
                ("moves".to_string(), texts(&[MOVE_A, MOVE_SNAP])),
                ("folders_moved".to_string(), texts(&["/w/a"])),
                ("folders_left".to_string(), texts(&["/w/c"])),
                ("zone_folders".to_string(), texts(&["/w/core"])),
            ],
        }
    );
}

#[test]
fn a_repeat_is_already_done_with_the_records_moves() {
    let outcome = ApplyOutcome::Repeated(record(OpPhase::Done, two_moves(), Some(OpResult::Moved)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "already-done");
    assert_eq!(report.lines, vec![MOVE_A.to_string(), MOVE_SNAP.to_string()]);
    assert_eq!(report.next, "ccwuji log --key restore-1");
}

#[test]
fn a_repeat_names_each_folder_left_alone_because_its_ref_moved_on() {
    let outcome = ApplyOutcome::Repeated(record(OpPhase::Done, two_moves(), Some(OpResult::Moved)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[PathBuf::from("/w/a")], &[]);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "already-done");
    assert_eq!(
        report.lines,
        vec![
            MOVE_A.to_string(),
            MOVE_SNAP.to_string(),
            "the folder /w/a stays: its ref has moved on since op op-new".to_string(),
        ]
    );
    assert_eq!(report.fields[4], ("folders_left".to_string(), texts(&["/w/a"])));
}

#[test]
fn a_restore_with_no_moves_says_every_ref_already_holds_its_value() {
    let outcome = ApplyOutcome::Done(record(OpPhase::Done, Vec::new(), Some(OpResult::Moved)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
    assert_eq!(report.lines, vec!["every ref already holds its value as of op op-1".to_string()]);
    assert_eq!(report.fields[2], ("moves".to_string(), texts(&[])));
}

#[test]
fn a_failed_restore_names_the_stale_ref_and_points_at_its_log() {
    let stale = OpResult::Stale { refname: "refs/wuji/snap/core/a".to_string(), actual: Some(oid('d')) };
    let outcome = ApplyOutcome::Failed(record(OpPhase::Failed, two_moves(), Some(stale)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "not-moved");
    assert_eq!(
        report.lines,
        vec![
            "refs/wuji/snap/core/a was not where it was read (it holds dddddddddddddddddddddddddddddddddddddddd), \
             so nothing moved"
        ]
    );
    assert_eq!(report.next, "ccwuji log --ref refs/wuji/snap/core/a");
}

#[test]
fn a_failed_restore_not_moved_names_its_first_ref() {
    let not_moved =
        OpResult::NotMoved { refs: vec![("refs/heads/req/core/a".to_string(), None), ("refs/x".to_string(), None)] };
    let outcome = ApplyOutcome::Failed(record(OpPhase::Failed, two_moves(), Some(not_moved)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
    assert_eq!(
        report.lines,
        vec!["refs/heads/req/core/a was not where it was read (it holds nothing), so nothing moved"]
    );
    assert_eq!(report.next, "ccwuji log --ref refs/heads/req/core/a");
}

#[test]
fn a_failed_restore_refused_by_its_step_says_why_and_points_at_the_first_moves_log() {
    let refused = OpResult::StepRefused { why: "the guard refused the move".to_string() };
    let outcome = ApplyOutcome::Failed(record(OpPhase::Failed, two_moves(), Some(refused)));
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "not-moved");
    assert_eq!(report.lines, vec!["refused by its step: the guard refused the move"]);
    assert_eq!(report.next, "ccwuji log --ref refs/heads/req/core/a");
}

#[test]
fn a_zone_folder_already_at_the_restored_value_says_so() {
    let outcome = ApplyOutcome::Repeated(record(OpPhase::Done, two_moves(), Some(OpResult::Moved)));
    let at_tip = zone(ZoneFolderOutcome::AtTip { folder: PathBuf::from("/w/core") });
    let report = restore_report(&outcome, "op-1", &[], &[], &[], &[at_tip]);
    assert_eq!(report.lines[2], "the zone folder /w/core already stands at its ref's restored value");
    assert_eq!((report.owner, report.next), (None, "ccwuji log --key restore-1".to_string()));
    assert_eq!(report.fields[5], ("zone_folders".to_string(), texts(&["/w/core"])));
}

/// A row: its name, the followed folder, then the line, owner, next and zone_folders the report gives.
type Row = (
    &'static str,
    Result<FollowedFolder, String>,
    &'static str,
    Option<&'static str>,
    &'static str,
    &'static [&'static str],
);

#[test]
fn a_zone_folder_not_moved_or_left_or_unlisted_says_so_and_keeps_restores_answer() {
    let rows: [Row; 3] = [
        (
            "in the way",
            Ok(FollowedFolder::Brought(in_the_way())),
            "zone folder /w/core not moved: local changes are in the way at src/f",
            Some("the zone's coordinator"),
            "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, \
             and leave the index as it is; then ccwuji folder refresh /w/core --actor <name>",
            &["/w/core"],
        ),
        (
            "on a partner merge",
            Ok(FollowedFolder::OnMerge(PathBuf::from("/w/core"))),
            "left /w/core: on a partner merge for a run; ccwuji folder refresh brings it to the tip",
            None,
            "ccwuji log --key restore-1",
            &["/w/core"],
        ),
        (
            "no worktree list",
            Err("git could not list the repository's worktrees".to_string()),
            "zone folder of zone core not moved: git could not list the repository's worktrees",
            Some("the zone's coordinator"),
            "once git answers again, run ccwuji folder refresh --actor <name> in zone core's folder",
            &[],
        ),
    ];
    for (name, followed, line, owner, next, paths) in rows {
        let outcome = ApplyOutcome::Done(record(OpPhase::Done, two_moves(), Some(OpResult::Moved)));
        let report = restore_report(&outcome, "op-1", &[], &[], &[], &[("core".to_string(), followed)]);
        assert_eq!((report.exit, report.outcome.as_str()), (ExitCode::Done, "restored"), "{name}");
        assert_eq!(report.lines, vec![MOVE_A.to_string(), MOVE_SNAP.to_string(), line.to_string()], "{name}");
        assert_eq!((report.owner.as_deref(), report.next.as_str()), (owner, next), "{name}");
        assert_eq!(report.fields[5], ("zone_folders".to_string(), texts(paths)), "{name}");
    }
}

#[test]
fn the_key_and_the_ref_in_restores_next_print_as_one_shell_word() {
    let stale = OpResult::Stale { refname: "refs/heads/my zone".to_string(), actual: None };
    let mut spaced_key = record(OpPhase::Done, two_moves(), Some(OpResult::Moved));
    spaced_key.key = "restore 1".to_string();
    let rows = [
        (
            "a ref with a space",
            ApplyOutcome::Failed(record(OpPhase::Failed, two_moves(), Some(stale))),
            "ccwuji log --ref 'refs/heads/my zone'",
        ),
        ("a key with a space", ApplyOutcome::Done(spaced_key), "ccwuji log --key 'restore 1'"),
    ];
    for (name, outcome, next) in rows {
        let report = restore_report(&outcome, "op-1", &[], &[], &[], &[]);
        assert_eq!(fill_next_words(&report.next, |word| shell_word_for(word, false)), next, "{name}");
    }
}
