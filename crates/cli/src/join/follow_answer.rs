use folders::Folders;
use verbs::report::{with_moved_first, Holder, Report};
use verbs::request_base::recorded_base_of;
use verbs::zone_folder_move::{follow_zone_folder, followed_folder_note, FollowedFolder};
use wuji_api::LogOps;
use wuji_system::System;
use wuji_types::{BaseJoinAnswer, JoinAnswer, Oid, RecordedBase, SnapshotTarget};

use super::nothing_to_join_report::nothing_to_join_report;
use super::partners_conflicted_report::partners_conflicted_report;
use super::{move_refusal_report, read_pending_move, rewrite_record_to, RequestRun};
use crate::folder::{move_folder_with_config, own_folder_gone};
use crate::save::{request_of_target, rewritten_base_line};

const VERB: &str = "join";

pub(super) fn follow_answer<L: LogOps>(
    run: &RequestRun,
    log: &L,
    answer: &BaseJoinAnswer,
    moved: Option<&str>,
) -> Result<Option<Result<FollowedFolder, String>>, Report> {
    let (own_zone, request, _) = request_of_target(&run.target, &run.folder.toplevel, VERB)?;
    let folders = Folders::new(&run.git, log, &System);
    let follow_zone = || follow_zone_folder(&run.git, log, &folders, &System, run.config, own_zone);
    let request_ref = &run.request_ref;
    match answer {
        BaseJoinAnswer::Plain(JoinAnswer::Rebased { from, to, .. }) => {
            let done = format!("rebased: {request_ref} moved from {from} to {to}, replayed onto the zone");
            let after = read_pending_move(&run.git, &run.folder.common, request_ref)
                .and_then(|found| found.map_or(Ok(None), |(_, base)| base));
            rewrite_then_move(run, log, after, (from, to), done, moved).map(|()| None)
        }
        BaseJoinAnswer::ZoneJoined { zone_ref, from, request_from, to, .. } => {
            let done = format!(
                "joined: {zone_ref} moved from {from} to {to}; {request_ref} moved from {request_from} to {to}"
            );
            let on_zone = RecordedBase { base: from.clone(), partners: Vec::new() };
            let request_moved = rewrite_then_move(run, log, Ok(Some(on_zone)), (request_from, to), done, moved);
            match (request_moved, from == to) {
                (Ok(()), true) => Ok(None),
                (Ok(()), false) => Ok(follow_zone()),
                (Err(report), true) => Err(report),
                (Err(report), false) => Err(with_followed(report, own_zone, follow_zone())),
            }
        }
        BaseJoinAnswer::Rebased { from, to, base, .. } => {
            let onto =
                if base.partners.is_empty() { "the zone".to_string() } else { format!("a new merge {}", base.base) };
            let done = format!("rebased: {request_ref} moved from {from} to {to}, replayed onto {onto}");
            rewrite_then_move(run, log, Ok(Some(recorded_base_of(base))), (from, to), done, moved).map(|()| None)
        }
        BaseJoinAnswer::PartnersConflicted { zone, files } => {
            Err(partners_conflicted_report(own_zone, zone, files, moved))
        }
        BaseJoinAnswer::NothingToJoin { base } => {
            Err(nothing_to_join_report(own_zone, request, base, moved))
        }
        BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { .. }) => Ok(follow_zone()),
        BaseJoinAnswer::Plain(_) => Ok(None),
    }
}

fn rewrite_then_move<L: LogOps>(
    run: &RequestRun,
    log: &L,
    base: Result<Option<RecordedBase>, String>,
    (from, to): (&Oid, &Oid),
    done: String,
    moved: Option<&str>,
) -> Result<(), Report> {
    let (git, folder) = (&run.git, &run.folder.toplevel);
    let line = base.as_ref().ok().and_then(Option::as_ref).map(|base| rewritten_base_line(folder, &base.base));
    let before = with_moved_first(moved, Vec::new());
    let rewritten = if rewrite_record_to(run, &System, VERB, base, &before, Some(&done))? { line } else { None };
    let (SnapshotTarget::Request { actor, .. } | SnapshotTarget::Checkout { actor, .. }) = &run.target;
    move_folder_with_config(git, log, run.config, folder, from, to, None, actor, run.folders_wait)
        .map_err(|error| {
            let earlier = with_moved_first(moved, [done.clone()].into_iter().chain(rewritten).collect());
            own_folder_gone(VERB, &error, folder, earlier)
                .unwrap_or_else(|| move_refusal_report(&error, vec![done], moved, Holder::Request))
        })
}

pub(super) fn with_followed(mut report: Report, zone: &str, followed: Option<Result<FollowedFolder, String>>) -> Report {
    let Some((line, next)) = followed.and_then(|followed| followed_folder_note(zone, &followed)) else {
        return report;
    };
    if report.outcome == "folder-gone" {
        report.lines.insert(report.lines.len().saturating_sub(1), line);
        return report;
    }
    report.lines.push(line);
    if let Some(next) = next {
        report.owner = Some("the zone's coordinator".to_string());
        report.next = format!("{next}; and in the request folder: {}", report.next);
    }
    report
}
