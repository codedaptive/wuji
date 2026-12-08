//! release_partners: takes a request off its partners, replaying its own commits onto the zone commit its partner
//! merge was made on. It takes no lock: the caller holds join-<zone> and has run recover.
//! No unit test: it only composes git reads, replay and one op; release_op_tests, base_values_tests and
//! op_applied_tests cover its parts, and tests/partner_base/release.rs covers it in a throwaway repository: a release
//! with and without commits of its own, a conflicted release that moves nothing, and a base with no partners.

use crate::base_values::base_values;
use crate::op_applied::op_applied;
use crate::release_op::release_op;
use crate::{replay, JoinError, JoinRunError, ReleaseAnswer, ReplayResult, RequestBase};
use gitio::Git;
use oplog::{apply_with_values, new_op_id, unix_now};

/// Releases `request_ref` (a full ref name), made on `base`, from its partners. The caller holds join-<zone>, has
/// run recover, has finished any pending folder move and has saved the folder. `_zone` names the zone only: the
/// zone ref is neither read nor moved. A base with no partners answers NotOnPartners and reads nothing. Otherwise
/// Z is the base's first parent (the zone commit make_partner_merge merged onto), used even when the zone has moved
/// since, and the commits of `base.base..request tip` are replayed onto Z. Clean: one `join-rebase` op, naming
/// `actor`, moves the request ref from its tip to the replayed tip (Z itself when the request has no commits of its
/// own) and records base_values(base, {Z, no partners}); the answer is Released. Conflicted: no ref moves, no
/// state is written and nothing is logged. A base with no parent is refused as Replay(RootCommit); a missing
/// request ref as RequestMissing.
pub fn release_partners(
    git: &Git,
    _zone: &str,
    request_ref: &str,
    base: &RequestBase,
    actor: &str,
) -> Result<ReleaseAnswer, JoinRunError> {
    if base.partners.is_empty() {
        return Ok(ReleaseAnswer::NotOnPartners);
    }
    let zone_side = git
        .commit_info(&base.base)
        .map_err(JoinRunError::Git)?
        .parents
        .into_iter()
        .next()
        .ok_or_else(|| JoinRunError::Replay(JoinError::RootCommit(base.base.clone())))?;
    let from = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    match replay(git, &base.base, request_ref, &zone_side).map_err(JoinRunError::Replay)? {
        ReplayResult::Clean(to) => {
            let common = git.common_dir().map_err(JoinRunError::Git)?;
            let op = release_op(request_ref, &from, &to, &zone_side, new_op_id(), actor, unix_now());
            let after = RequestBase { base: zone_side, partners: vec![] };
            let values = base_values(base, &after);
            op_applied(apply_with_values(git, &common, &op, &values).map(|valued| valued.outcome))?;
            Ok(ReleaseAnswer::Released { from, to, base: after })
        }
        ReplayResult::Conflicted { files, .. } => Ok(ReleaseAnswer::Conflicted { files }),
    }
}
