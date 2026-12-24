use crate::after_publish::{read_zone_records, replay_records};
use crate::squash::{extend_settled, squash_base, squash_commit, SquashStep};
use crate::squash_part::{
    record_squash_part, reorder_zone, squash_part_error_from_read, squash_part_op, Reorder, SquashPartAnswer,
    SquashPartError, ZoneCommit, ZoneOrder,
};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, RefMove, Settled};

#[allow(clippy::too_many_arguments)]
pub(crate) fn squash_reordered<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    zone: &str,
    (origin, tip, base): &(Oid, Oid, Oid),
    commits: &[ZoneCommit],
    order: &ZoneOrder,
    (actor, message): (&str, Option<&str>),
    receipts: &Receipts,
) -> Result<Settled<SquashPartAnswer>, SquashPartError> {
    let Reorder { new_tip, mapped, source, mut settled } =
        match reorder_zone(git, join, commits, order, base, tip, receipts)? {
            Ok(reorder) => reorder,
            Err(refusal) => return Ok(refusal),
        };
    let base = squash_base(git, origin, &source)?;
    let step = squash_commit(git, log, join, zone, origin, source, &base, message, receipts)?;
    extend_settled(&mut settled, step.settled);
    let new = match step.answer {
        SquashStep::Answered(answer) => return Ok(Settled { answer: SquashPartAnswer::Squashed(answer), settled }),
        SquashStep::New(new) => new,
    };
    let records = read_zone_records(git, zone, None).map_err(squash_part_error_from_read)?;
    let squash = RefMove { refname: new.refname, old: new.prior, new: new.squash.commit.clone() };
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_move = RefMove { refname: zone_ref, old: Some(tip.clone()), new: new_tip.clone() };
    let records = replay_records(zone, &mapped, &records);
    let op = squash_part_op(&squash, &zone_move, records, log.new_op_id(), actor, log.unix_now());
    record_squash_part(log, &op)?;
    let answer = SquashPartAnswer::Reordered { squash: new.squash, zone_old: tip.clone(), zone_new: new_tip };
    Ok(Settled { answer, settled })
}
