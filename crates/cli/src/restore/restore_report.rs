//! The report of a `ccwuji restore` that oplog::restore answered.

use std::path::PathBuf;

use gitio::Oid;
use oplog::{ApplyOutcome, OpResult, RefMove};

use crate::report::{is_zero_oid, next_word, ExitCode, OutValue, Report};
use crate::zone_folder_move::{followed_folder_note, FollowedFolder, ZoneFolderOutcome};

/// Done is exit 0 "restored"; Repeated (the same key ran before) exit 0 "already-done"; both name next
/// "ccwuji log --key <key>". Failed is exit 3 "not-moved": a ref was not where it was read, or the op's step refused
/// it, and nothing moved; next "ccwuji log --ref <that ref>" (the first move's ref when the record names none). Lines:
/// each move of the record, "<ref> <old|absent> -> <new|deleted>" (or "every ref already holds its value as of op
/// <op_id>" when there is none; for Failed, the ref that stood in the way instead, or "refused by its step: <why>");
/// each folder `moved`; each folder already `in_place`; each folder `left_alone` because its ref has moved
/// on since the record's op (a repeat never reapplies its move after a later mover), "the folder <path>
/// stays: its ref has moved on since op <record op id>"; each zone folder followed (followed_zone_lines): Moved
/// "moved the zone folder <path> to its ref's restored value", AtTip "the zone folder <path> already stands at its
/// ref's restored value", any other followed_folder_note's line (a folder not moved, one left on its partner merge,
/// no worktree list, or a zone ref git could not read). The first note with a next makes the owner "the zone's
/// coordinator" and next that note's next; exit and outcome stay restore's. The key and the ref in restore's own
/// next go in as fill-in words (report::next_word): the printed next shows each as one shell word, --json raw.
/// Fields: op_id, key, moves, folders_moved, folders_left and zone_folders (the paths of the followed zone folders).
pub fn restore_report(
    outcome: &ApplyOutcome,
    op_id: &str,
    moved: &[PathBuf],
    in_place: &[PathBuf],
    left_alone: &[PathBuf],
    zone_folders: &[(String, Result<FollowedFolder, String>)],
) -> Report {
    let (record, exit, word) = match outcome {
        ApplyOutcome::Done(record) => (record, ExitCode::Done, "restored"),
        ApplyOutcome::Repeated(record) => (record, ExitCode::Done, "already-done"),
        ApplyOutcome::Failed(record) => (record, ExitCode::Refused, "not-moved"),
    };
    let moves: Vec<String> = record.moves.iter().map(move_line).collect();
    let mut lines = match outcome {
        ApplyOutcome::Failed(_) => vec![stale_line(record.result.as_ref(), &record.moves)],
        _ if moves.is_empty() => vec![format!("every ref already holds its value as of op {op_id}")],
        _ => moves.clone(),
    };
    lines.extend(moved.iter().map(|path| format!("moved the folder {} to its ref's restored value", path.display())));
    lines.extend(
        in_place.iter().map(|path| format!("the folder {} already stands at its ref's restored value", path.display())),
    );
    lines.extend(left_alone.iter().map(|path| {
        format!("the folder {} stays: its ref has moved on since op {}", path.display(), record.op_id)
    }));
    let (zone_lines, zone_next, zone_paths) = followed_zone_lines(zone_folders);
    lines.extend(zone_lines);
    let (owner, next) = match (outcome, zone_next) {
        (_, Some(next)) => (Some("the zone's coordinator".to_string()), next),
        (ApplyOutcome::Failed(_), None) => {
            (None, format!("ccwuji log --ref {}", next_word(stale_ref(record.result.as_ref(), &record.moves))))
        }
        (_, None) => (None, format!("ccwuji log --key {}", next_word(&record.key))),
    };
    Report {
        verb: "restore".to_string(),
        exit,
        outcome: word.to_string(),
        lines,
        owner,
        next,
        fields: vec![
            ("op_id".to_string(), OutValue::Text(op_id.to_string())),
            ("key".to_string(), OutValue::Text(record.key.clone())),
            ("moves".to_string(), OutValue::Texts(moves)),
            ("folders_moved".to_string(), OutValue::Texts(moved.iter().map(|p| p.display().to_string()).collect())),
            ("folders_left".to_string(), OutValue::Texts(left_alone.iter().map(|p| p.display().to_string()).collect())),
            ("zone_folders".to_string(), OutValue::Texts(zone_paths)),
        ],
    }
}

/// Each followed zone folder's line, the first next a note replaces restore's with, and the paths of the followed
/// folders that have one.
fn followed_zone_lines(
    zone_folders: &[(String, Result<FollowedFolder, String>)],
) -> (Vec<String>, Option<String>, Vec<String>) {
    let (mut lines, mut next, mut paths) = (Vec::new(), None, Vec::new());
    for (zone, followed) in zone_folders {
        let line = match followed {
            Ok(FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder })) => {
                format!("moved the zone folder {} to its ref's restored value", folder.display())
            }
            Ok(FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder })) => {
                format!("the zone folder {} already stands at its ref's restored value", folder.display())
            }
            _ => {
                let Some((line, its_next)) = followed_folder_note(zone, followed) else { continue };
                next = next.or(its_next);
                line
            }
        };
        lines.push(line);
        paths.extend(followed_path(followed).map(|folder| folder.display().to_string()));
    }
    (lines, next, paths)
}

/// The followed folder's path; none for NoFolder and for an Err (a worktree list or a zone ref git could not read).
fn followed_path(followed: &Result<FollowedFolder, String>) -> Option<&PathBuf> {
    match followed {
        Ok(FollowedFolder::OnMerge(folder))
        | Ok(FollowedFolder::Brought(
            ZoneFolderOutcome::AtTip { folder }
            | ZoneFolderOutcome::Moved { folder }
            | ZoneFolderOutcome::Refused { folder, .. }
            | ZoneFolderOutcome::Failed { folder, .. },
        )) => Some(folder),
        Ok(FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)) | Err(_) => None,
    }
}

fn move_line(m: &RefMove) -> String {
    let old = m.old.as_ref().map_or("absent", Oid::as_str);
    let new = if is_zero_oid(&m.new) { "deleted" } else { m.new.as_str() };
    format!("{} {old} -> {new}", m.refname)
}

/// The first ref the failed record names as not where it was read; the first move's ref when it names none (a step
/// refusal names no ref).
fn stale_ref<'a>(result: Option<&'a OpResult>, moves: &'a [RefMove]) -> &'a str {
    let named = match result {
        Some(OpResult::Stale { refname, .. }) => Some(refname),
        Some(OpResult::NotMoved { refs }) => refs.first().map(|(refname, _)| refname),
        Some(OpResult::StepRefused { .. }) | Some(OpResult::Moved) | None => None,
    };
    named.or_else(|| moves.first().map(|m| &m.refname)).map_or("", String::as_str)
}

/// The failed record's line: the ref that stood in the way and what it held, or why the op's step refused it.
fn stale_line(result: Option<&OpResult>, moves: &[RefMove]) -> String {
    let held = match result {
        Some(OpResult::StepRefused { why }) => return format!("refused by its step: {why}"),
        Some(OpResult::Stale { actual, .. }) => actual.as_ref(),
        Some(OpResult::NotMoved { refs }) => refs.first().and_then(|(_, actual)| actual.as_ref()),
        Some(OpResult::Moved) | None => None,
    };
    let refname = stale_ref(result, moves);
    let held = held.map_or("nothing", Oid::as_str);
    format!("{refname} was not where it was read (it holds {held}), so nothing moved")
}
