//! zone_resolve_report: the answer of a resolve in a zone folder that land's resolve_zone_replay ran to an answer
//! (SPEC-cli 03, "In a zone folder").

use std::path::PathBuf;

use land::{ZoneMove, ZoneResolved};

use crate::after_publish::zone_move_lines;
use crate::report::{failure_report, ExitCode, OutValue, Report};
use crate::zone_folder_move::{zone_folder_lines, zone_folder_not_moved, ZoneFolderOutcome};
use crate::zone_pause::PausedZone;

const VERB: &str = "resolve";
const FIX_NEXT: &str = "fix the files, then ccwuji resolve";

/// `paused` is the pause this run read, before land's call. Every answer but a clean Moved is owned by the zone's
/// coordinator, and carries the member `zone`.
/// FilesWritten (the first run) is exit 1 "files-written", as a request's first run: the paused commit's conflicted
/// versions written, each file written, each path skipped and each submodule with its step. Paused (conflicted again
/// on a later commit) is exit 1 "conflicted": the new commit and origin, then each file. Both: next `fix the files,
/// then ccwuji resolve`.
/// Moved is the zone's move (zone_move_lines: the move, then each request that rebases at its next join), then
/// what became of the zone folder (`folder`): brought or already at the new tip is zone_folder_lines' line, exit 0
/// "moved", next `ccwuji status`; refused or failed is zone_folder_not_moved's line and next, which then notes that
/// the resolution stays in the zone's history, which ends at the new tip (a later replayed commit may have changed a
/// resolved path, so the new tip's copy of a file is not always the resolved one), exit 3 "folder-not-moved" or exit 5
/// "folder-failed", the zone's move kept. Last, `zone <zone> is on origin <id>; the next after-publish moves it on`. A Moved whose zone_move is not ZoneMove::Moved, which land never gives, is
/// failure_report.
pub fn zone_resolve_report(
    paused: &PausedZone,
    zone: &str,
    answer: &ZoneResolved,
    folder: Option<&ZoneFolderOutcome>,
) -> Report {
    let texts = |paths: &[PathBuf]| paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>();
    let text = |name: &str, value: String| (name.to_string(), OutValue::Text(value));
    let (exit, outcome, lines, fields, next) = match answer {
        ZoneResolved::FilesWritten { written, skipped, gitlinks } => {
            let commit = &paused.commit;
            let mut lines =
                vec![format!("files written: the conflicted versions of commit {commit}, markers included; no ref moved")];
            lines.extend(texts(written).into_iter().map(|path| format!("  {path}")));
            lines.extend(
                texts(skipped).into_iter().map(|path| format!("skipped (no version in the conflicted tree): {path}")),
            );
            lines.extend(texts(gitlinks).into_iter().map(|path| {
                format!("submodule {path}: set its commit in the folder, then ccwuji resolve")
            }));
            let fields = vec![
                text("commit", commit.to_string()),
                ("files".to_string(), OutValue::Texts(texts(written))),
                ("skipped".to_string(), OutValue::Texts(texts(skipped))),
                ("gitlinks".to_string(), OutValue::Texts(texts(gitlinks))),
            ];
            (ExitCode::Conflict, "files-written", lines, fields, FIX_NEXT.to_string())
        }
        ZoneResolved::Paused(pause) => {
            let mut lines = vec![format!(
                "conflicted again: replaying {} onto origin {} conflicts in these files; the zone did not move:",
                pause.commit, pause.origin
            )];
            lines.extend(texts(&pause.files).into_iter().map(|path| format!("  {path}")));
            let fields =
                vec![text("commit", pause.commit.to_string()), ("files".to_string(), OutValue::Texts(texts(&pause.files)))];
            (ExitCode::Conflict, "conflicted", lines, fields, FIX_NEXT.to_string())
        }
        ZoneResolved::Moved { zone_move: zone_move @ ZoneMove::Moved { old, new, rebase, .. }, .. } => {
            let mut lines = zone_move_lines(zone_move);
            let not_moved = folder.and_then(|outcome| zone_folder_not_moved(zone, outcome)).map(|(line, next)| {
                (line, format!("{next} (the resolution stays in zone/{zone}'s history, which ends at {new})"))
            });
            let (exit, outcome, next) = match (not_moved, folder) {
                (Some((line, next)), Some(ZoneFolderOutcome::Failed { .. })) => {
                    lines.push(line);
                    (ExitCode::Failure, "folder-failed", next)
                }
                (Some((line, next)), _) => {
                    lines.push(line);
                    (ExitCode::Refused, "folder-not-moved", next)
                }
                (None, Some(outcome)) => {
                    lines.extend(zone_folder_lines(zone, new, outcome));
                    (ExitCode::Done, "moved", "ccwuji status".to_string())
                }
                (None, None) => (ExitCode::Done, "moved", "ccwuji status".to_string()),
            };
            lines.push(format!("zone {zone} is on origin {}; the next after-publish moves it on", paused.origin));
            let fields = vec![
                text("from", old.to_string()),
                text("to", new.to_string()),
                ("rebase".to_string(), OutValue::Texts(rebase.iter().map(|request| request.name.clone()).collect())),
            ];
            (exit, outcome, lines, fields, next)
        }
        ZoneResolved::Moved { .. } => {
            return failure_report(VERB, "land's zone resolve answered a zone move other than Moved, which it never gives");
        }
    };
    Report {
        verb: VERB.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines,
        owner: (exit != ExitCode::Done).then(|| "the zone's coordinator".to_string()),
        next,
        fields: std::iter::once(text("zone", zone.to_string())).chain(fields).collect(),
    }
}
