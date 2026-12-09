//! squash_reordered: a zone put in a new order and squashed from P, the squash ref and the zone branch moved by one
//! op with the replay records, its receipt paths settled.
//! No unit test: it runs git, join and the op log; decide_order_tests covers the order and squash_part_op_tests the
//! op. Covered by tests/squash_part_zit/reorder_cases.rs through squash_part_with_commit_hooks_settling, and its
//! receipts by squash_part_reorders_with_settled_receipts through squash_part_with_commit_hooks_settling.

use crate::after_publish::{read_zone_records, replay_records};
use crate::squash::{extend_settled, squash_base, squash_commit, SquashStep};
use crate::squash_part::{
    record_squash_part, reorder_zone, squash_part_error_from_read, squash_part_op, Reorder, SquashPartAnswer,
    SquashPartError, ZoneCommit, ZoneOrder,
};
use gitio::{Git, Oid};
use join::{Receipts, Settled};
use oplog::{new_op_id, unix_now, RefMove};

/// The third argument is squash_bounds' (origin, zone tip, base); the sixth the op's actor and the caller's message.
/// reorder_zone (its replays settling `receipts` to the running tip) refusing passes through with the paths it
/// settled, nothing moved. Otherwise the squash is made from P with base squash_base(origin, P), as
/// squash_with_commit_hooks_settling makes it from the zone tip, `receipts` settled to origin: an Answered squash
/// (Nothing, Conflicted, Same) is Squashed with nothing moved and no op. A new squash commit is recorded by one
/// `land-squash-part` op moving the squash ref (from the commit at it, or absent) to it, `refs/heads/zone/<zone>` from
/// the old tip to the new one, and the replay records of the replayed commits (replay_records over the zone's records):
/// Reordered. The answer comes with the reorder's settled paths, then the squash's not among them.
pub(crate) fn squash_reordered(
    git: &Git,
    zone: &str,
    (origin, tip, base): &(Oid, Oid, Oid),
    commits: &[ZoneCommit],
    order: &ZoneOrder,
    (actor, message): (&str, Option<&str>),
    receipts: &Receipts,
) -> Result<Settled<SquashPartAnswer>, SquashPartError> {
    let Reorder { new_tip, mapped, source, mut settled } =
        match reorder_zone(git, commits, order, base, tip, receipts)? {
            Ok(reorder) => reorder,
            Err(refusal) => return Ok(refusal),
        };
    let base = squash_base(git, origin, &source)?;
    let step = squash_commit(git, zone, origin, source, &base, message, receipts)?;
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
    record_squash_part(git, &squash_part_op(&squash, &zone_move, records, new_op_id(), actor, unix_now()))?;
    let answer = SquashPartAnswer::Reordered { squash: new.squash, zone_old: tip.clone(), zone_new: new_tip };
    Ok(Settled { answer, settled })
}
