// codechi:test rit
//! kept_report: a keep is "kept"; a keep finished on repeat is "already-done"; re-made orphans are named first.

use std::path::PathBuf;

use folders::FolderError;
use gitio::Oid;
use oplog::{LockError, LockRecord};

use super::{folder_error_report, kept_report, with_remade_lines};
use crate::report::{ExitCode, OutValue, Report};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).expect("a valid oid")
}

fn report(outcome: &str, lines: Vec<String>, remade: Vec<String>) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines,
        owner: None,
        next: "go on with the request in its own folder".to_string(),
        fields: vec![
            ("k".to_string(), OutValue::Number(2)),
            ("old".to_string(), OutValue::Text(OLD.to_string())),
            ("new".to_string(), OutValue::Text(NEW.to_string())),
            ("remade".to_string(), OutValue::Texts(remade)),
        ],
    }
}

#[test]
fn a_keep_is_kept() {
    assert_eq!(
        kept_report(2, &oid(OLD), &oid(NEW), &[], false),
        report(
            "kept",
            vec![
                format!("kept attempt 2: the request branch moved from {OLD} to {NEW}"),
                "the request folder holds attempt 2's work; the attempt folders and try branches are gone".to_string(),
            ],
            Vec::new()
        )
    );
}

#[test]
fn a_keep_finished_on_repeat_is_already_done() {
    assert_eq!(
        kept_report(2, &oid(OLD), &oid(NEW), &[], true),
        report(
            "already-done",
            vec![
                format!("attempt 2 was kept before: the request branch had moved from {OLD} to {NEW}"),
                "the request folder holds attempt 2's work; the attempt folders and try branches are gone".to_string(),
            ],
            Vec::new()
        )
    );
}

#[test]
fn re_made_orphans_are_named_first() {
    assert_eq!(
        kept_report(2, &oid(OLD), &oid(NEW), &[PathBuf::from("/w/tries/try-1")], false),
        report(
            "kept",
            vec![
                "re-made the orphan attempt folder /w/tries/try-1".to_string(),
                format!("kept attempt 2: the request branch moved from {OLD} to {NEW}"),
                "the request folder holds attempt 2's work; the attempt folders and try branches are gone".to_string(),
            ],
            vec!["/w/tries/try-1".to_string()]
        )
    );
}

#[test]
fn a_remake_stopped_partway_names_what_it_remade_before_its_refusal() {
    let busy = FolderError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/folders.lock"),
        holder: LockRecord { start: None, pid: 42, host: "build-7".to_string(), key: "sweep".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    });
    let gone = FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/try-3") };
    let two = vec![PathBuf::from("/w/try-2"), PathBuf::from("/w/try-1")];
    let named = ["re-made the orphan attempt folder /w/try-2", "re-made the orphan attempt folder /w/try-1"];
    for (error, remade, exit, first) in [
        (&busy, two.clone(), ExitCode::Busy, named.to_vec()),
        (&gone, two, ExitCode::Refused, named.to_vec()),
        (&busy, Vec::new(), ExitCode::Busy, Vec::new()),
    ] {
        let refusal = folder_error_report("keep", error);
        let reported = with_remade_lines(refusal.clone(), &remade);
        let lines: Vec<String> = first.iter().map(ToString::to_string).chain(refusal.lines.clone()).collect();
        assert_eq!(reported.exit, exit, "{error:?}");
        assert_eq!(reported, Report { lines, ..refusal }, "{error:?} {remade:?}");
    }
}
