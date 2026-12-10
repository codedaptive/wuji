//! read_fix_held: for a fix, the zone commit standing for the source of the squash that is out.
//! No unit test: it runs git. Covered by tests/squash_part_zit through squash_part_with_commit_hooks_settling:
//! not_moved_cases.rs fix_joined_last_keeps_the_change_id_without_moving_the_zone (the source in the zone),
//! refusal_cases.rs fix_with_source_not_in_zone_is_refused_without_writes (neither) and reorder_cases.rs
//! successive_fixes_reorder_beside_the_source_and_keep_the_change_id (the second fix's source, the first fix's
//! replay, in the zone). No case here reads the source's replay record; read_held's own ZITs cover that branch.

use crate::after_publish::{read_held, SquashOfRead};
use crate::squash::read_squash;
use crate::squash_part::{squash_part_error_from_read, SquashPartAnswer, SquashPartError};
use gitio::{Git, Oid};

/// Reads S, the Wuji-Squash-Of of `squash` (the commit at the squash ref), as read_squash reads it, never by
/// read_squash_of, which would find a squash already on origin's line; its refusals (TrailerMissing,
/// TrailerMalformed, Git) pass through as Squash. Then the zone commit standing for S by after_publish's rule
/// (read_held against `tip`): S's replay record when `tip` holds it, else S when `tip` holds it. Neither is
/// Err(SourceNotInZone) naming S.
pub(crate) fn read_fix_held(
    git: &Git,
    zone: &str,
    squash: &Oid,
    tip: &Oid,
) -> Result<Result<Oid, SquashPartAnswer>, SquashPartError> {
    let squash_of = read_squash(git, squash)?.source;
    match read_held(git, zone, &squash_of, tip).map_err(squash_part_error_from_read)? {
        SquashOfRead::Found { held: Some(held), .. } => Ok(Ok(held)),
        _ => Ok(Err(SquashPartAnswer::SourceNotInZone { squash_of })),
    }
}
