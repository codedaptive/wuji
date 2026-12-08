//! check_squash_out: the squash already at a zone's squash ref, checked before a squash of part of the zone: not in
//! the landing in flight, and for a fix, out and unpublished, with the zone commit standing for its source.
//! No unit test: it runs git and reads the landing state; landing_member_tests covers the membership. Covered by
//! tests/squash_part_zit/refusal_cases.rs through squash_part_with_commit_hooks:
//! squash_in_landing_is_refused_without_writes, fix_requires_an_unpublished_squash_without_writes and
//! fix_with_source_not_in_zone_is_refused_without_writes, and by not_moved_cases.rs for the squash a fix keeps.

use crate::landing::read_landing_state;
use crate::squash::{read_prior_squash, squash_ref, SquashError};
use crate::squash_part::{read_fix_held, SquashPart, SquashPartAnswer, SquashPartError};
use crate::withdraw::landing_member;
use gitio::{Git, Oid};

/// Reads the commit at `refs/wuji/squash/<zone>` against `origin`. When there is one and it is a member of the
/// batch in the landing state, earlier or newest, Err(Landing) with its commit and that member's change ID (the
/// state is not resolved: resolving changes only the newest member's integration, never its squash). Without: Ok(None).
/// Fix: no commit, or one in origin, is Err(NoSquashOut); else read_fix_held's answer for it against `tip`. A git
/// failure is SquashError::Git and a prior squash's unreadable trailers SquashError::Trailers, as Squash; an
/// unreadable landing state is State.
pub(crate) fn check_squash_out(
    git: &Git,
    zone: &str,
    part: &SquashPart,
    origin: &Oid,
    tip: &Oid,
) -> Result<Result<Option<Oid>, SquashPartAnswer>, SquashPartError> {
    let prior = read_prior_squash(git, &squash_ref(zone), origin)?;
    if let Some(prior) = &prior {
        let common = git.common_dir().map_err(SquashError::Git)?;
        let state = read_landing_state(&common).map_err(SquashPartError::State)?;
        if let Some(member) = landing_member(state.as_ref(), &prior.commit) {
            let change_id = member.change_id.clone();
            return Ok(Err(SquashPartAnswer::Landing { commit: prior.commit.clone(), change_id }));
        }
    }
    match (part, prior) {
        (SquashPart::Without { .. }, _) => Ok(Ok(None)),
        (SquashPart::Fix { .. }, Some(prior)) if !prior.in_origin => {
            Ok(read_fix_held(git, zone, &prior.commit, tip)?.map(Some))
        }
        (SquashPart::Fix { .. }, _) => Ok(Err(SquashPartAnswer::NoSquashOut)),
    }
}
