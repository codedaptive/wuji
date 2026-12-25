//! zone_resolve_report: the answer of a resolve in a zone folder that land's resolve_zone_replay ran to an answer
//! (SPEC-cli 03, "In a zone folder").

use std::path::PathBuf;

use wuji_types::{ZoneMove, ZoneResolved};

use super::{failed_folder_answer, ResolvedFolder};
use crate::after_publish::zone_move_lines;
use verbs::report::{failure_report, ExitCode, OutValue, Report};
use verbs::zone_folder_move::{zone_folder_lines, zone_folder_not_moved};
use verbs::zone_pause::PausedZone;

const VERB: &str = "resolve";
const FIX_NEXT: &str = "fix the files, then ccwuji resolve --actor <name>";

/// `paused` is the pause this run read, before land's call. Every answer but a clean Moved is owned by the zone's
/// coordinator, and carries the member `zone`.
/// FilesWritten (the first run) is exit 1 "files-written", as a request's first run: the paused commit's conflicted
/// versions written, each file written, each path skipped and each submodule with its step. Paused (conflicted again
/// on a later commit) is exit 1 "conflicted": the new commit and origin, then each file. Both: next `fix the files,
/// then ccwuji resolve --actor <name>`, as resolve in a zone folder requires --actor.
/// Moved is the zone's move (zone_move_lines: the move, then each request that rebases at its next join), then
/// what became of the zone folder (`folder`, as bring_resolved_folder gave it): brought or already at the new tip is
/// zone_folder_lines' line, exit 0 "moved", next `ccwuji status`; refused is zone_folder_not_moved's line and next,
/// which then notes that the resolution stays in the zone's history, which ends at the new tip (a later replayed
/// commit may have changed a resolved path, so the new tip's copy of a file is not always the resolved one), exit 3
/// "folder-not-moved"; failed is exit 5 "folder-failed" with failed_folder_answer's line and next (where the index
/// stands, and restoring the index of the `conflicted` paths, every conflicted path of every round, from the old tip,
/// then a folder refresh). Either way the zone's move is kept. Last, `zone <zone> is on origin <id>; the next
/// after-publish moves it on`. A Moved whose zone_move is not ZoneMove::Moved, which land never gives, is
/// failure_report.
pub fn zone_resolve_report(
    paused: &PausedZone,
    zone: &str,
    answer: &ZoneResolved,
    folder: Option<&ResolvedFolder>,
    conflicted: &[PathBuf],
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
                format!("submodule {path}: set its commit in the folder, then ccwuji resolve --actor <name>")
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
        ZoneResolved::Moved { zone_move: zone_move @ ZoneMove::Moved { old, new, rebase, .. }, folder_tree } => {
            let mut lines = zone_move_lines(zone_move);
            let (exit, outcome, next) = match folder {
                Some(ResolvedFolder::Failed { folder, why, index_at }) => {
                    let (line, next) = failed_folder_answer(folder, why, *index_at, old, folder_tree, conflicted);
                    lines.push(line);
                    (ExitCode::Failure, "folder-failed", next)
                }
                Some(ResolvedFolder::Ended(ended)) => match zone_folder_not_moved(zone, ended) {
                    Some((line, next)) => {
                        lines.push(line);
                        let next = format!("{next} (the resolution stays in zone/{zone}'s history, which ends at {new})");
                        (ExitCode::Refused, "folder-not-moved", next)
                    }
                    None => {
                        lines.extend(zone_folder_lines(zone, new, ended));
                        (ExitCode::Done, "moved", "ccwuji status".to_string())
                    }
                },
                None => (ExitCode::Done, "moved", "ccwuji status".to_string()),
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

