use crate::after_publish::{
    decide_zone_case, paused_replay, published_records, read_publishing, read_zone_records, record_moves, records_op,
    replay_records, requests_to_rebase, zone_move_op, SquashOfRead, ZoneCase,
};
use crate::landing::landing_applied;
use crate::squash::read_tip;
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{
    AfterPublishError, MappedCommit, MappedReplay, Oid, Op, Receipts, RefMove, ReplayResult, Settled, ZoneMove,
    ZoneReplayPause, ZoneRequests,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn move_zone<G, L, J>(
    git: &G,
    log: &L,
    join: &J,
    origin: &Oid,
    zone: &ZoneRequests,
    publishing: bool,
    pausing: bool,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<(ZoneMove, Option<ZoneReplayPause>)>, AfterPublishError>
where
    G: ?Sized + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
{
    let zone_ref = format!("refs/heads/zone/{}", zone.zone);
    let tip = read_tip(git, &zone_ref).map_err(AfterPublishError::Squash)?;
    let base = git.merge_base(origin, &tip).map_err(AfterPublishError::Git)?.ok_or_else(|| {
        AfterPublishError::Unrelated { zone: zone.zone.clone(), origin: origin.clone(), tip: tip.clone() }
    })?;
    let squash_of = match publishing {
        false => SquashOfRead::NotPublishing,
        true => read_publishing(git, &zone.zone, origin, &tip, &base)?,
    };
    let (new, mapped, settled) = match decide_zone_case(&tip, &base, origin, &squash_of) {
        ZoneCase::NoSquashOf => return Err(AfterPublishError::NoSquashOf { zone: zone.zone.clone() }),
        ZoneCase::SquashOfNotInZone { squash_of } => {
            return Err(AfterPublishError::SquashOfNotInZone { zone: zone.zone.clone(), squash_of })
        }
        ZoneCase::Current => (None, vec![], vec![]),
        ZoneCase::Advance => (Some(origin.clone()), vec![], vec![]),
        ZoneCase::Replay { base } => {
            let Settled { answer: replay, settled } =
                join.replay_mapped(&base, &zone_ref, origin, receipts).map_err(AfterPublishError::Join)?;
            match replay.result {
                ReplayResult::Clean(new) => (Some(new), replay.mapped, settled),
                ReplayResult::Conflicted { ref commit, ref files, .. } => {
                    let pause = pause_when(git, &zone.zone, &tip, origin, &squash_of, &replay, pausing)?;
                    let (commit, files) = (commit.clone(), files.clone());
                    let answer = ZoneMove::Conflicted { zone: zone.zone.clone(), tip, commit, files };
                    return Ok(Settled { answer: (answer, pause), settled });
                }
            }
        }
    };
    let (deletes, writes) = record_changes(git, &zone.zone, &squash_of, &mapped)?;
    let Some(new) = new else {
        if !deletes.is_empty() {
            applied(log, records_op(&zone_ref, deletes, log.new_op_id(), actor, log.unix_now()))?;
        }
        return Ok(Settled { answer: (ZoneMove::Current { zone: zone.zone.clone(), tip }, None), settled });
    };
    let moves = record_moves(deletes, writes);
    applied(log, zone_move_op(&zone_ref, &tip, &new, moves, log.new_op_id(), actor, log.unix_now()))?;
    let rebase = requests_to_rebase(&zone.requests, &new);
    Ok(Settled { answer: (ZoneMove::Moved { zone: zone.zone.clone(), old: tip, new, rebase }, None), settled })
}

fn record_changes<G: ?Sized + GitRefs + GitHistory>(
    git: &G,
    zone: &str,
    squash_of: &SquashOfRead,
    mapped: &[MappedCommit],
) -> Result<(Vec<RefMove>, Vec<RefMove>), AfterPublishError> {
    let (source, held) = match squash_of {
        SquashOfRead::Found { commit, held } => (Some(commit), held.as_ref()),
        SquashOfRead::Superseded { commit } => (Some(commit), None),
        SquashOfRead::NotPublishing | SquashOfRead::Missing => (None, None),
    };
    if source.is_none() && mapped.is_empty() {
        return Ok((vec![], vec![]));
    }
    let records = read_zone_records(git, zone, held)?;
    let deletes = match source {
        Some(source) => published_records(zone, source, &records).map_err(AfterPublishError::Git)?,
        None => vec![],
    };
    Ok((deletes, replay_records(zone, mapped, &records)))
}

fn pause_when<G: ?Sized + GitRefs + GitHistory>(
    git: &G,
    zone: &str,
    tip: &Oid,
    origin: &Oid,
    squash_of: &SquashOfRead,
    replay: &MappedReplay,
    pausing: bool,
) -> Result<Option<ZoneReplayPause>, AfterPublishError> {
    if !pausing {
        return Ok(None);
    }
    let (deletes, writes) = record_changes(git, zone, squash_of, &replay.mapped)?;
    Ok(paused_replay(zone, tip, origin, replay, deletes, writes, vec![]))
}

fn applied<L: ?Sized + LogOps>(log: &L, op: Op) -> Result<(), AfterPublishError> {
    landing_applied(log.apply(&op)).map_err(AfterPublishError::Land)
}
