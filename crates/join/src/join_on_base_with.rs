//! join_on_base_with: joins a request made on a base to its zone, merging with the partners named, or, with none
//! named, with the record's own partners, as join_on_base. It takes no lock: the caller holds join-<zone> and has run
//! recover.
//! No unit test: it runs git, applies ops and, through pause, writes real files; decide_base_join_tests covers its
//! decision, decide_partner_side_tests the sides it reads, zone_request_op_tests and rebase_op_tests its ops,
//! after_replay_tests the paused state it keeps. tests/partner_base covers it in a throwaway repository, through
//! join_on_base and directly: partner_side.rs a request partner holding the joining request's own work merged as its
//! zone's tip, answered in as_zone, whose join keeps every own commit, and a partner named for a record with none
//! rebasing the request onto their merge; empty_names.rs empty names joining as join_on_base, the record's partners
//! kept: an unchanged zone and partners answer ZoneJoined, and a moved partner Rebased onto a new merge that keeps
//! it; the rest of tests/partner_base the paths join_on_base takes.

use crate::after_replay::after_replay;
use crate::after_replay_step::AfterReplayStep;
use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::decide_base_join::decide_base_join;
use crate::join_recording::join_recording;
use crate::pause::pause;
use crate::read_sides::read_sides;
use crate::rebased::rebased;
use crate::zone_joined::zone_joined;
use crate::{
    make_partner_merge, replay, BaseJoinAnswer, BaseJoinWith, JoinAnswer, JoinRunError, Joining, PartnerMerge,
    PartnerName, RequestBase,
};
use gitio::{Git, Oid};
use std::borrow::Cow;
use std::path::Path;

/// Joins `request_ref` (a full ref name), made on `base`, to zone `zone` (ref `refs/heads/zone/<zone>`, a missing
/// one ZoneMissing), merging with the partners `names`, in order. Empty `names` mean the record's own partners, by
/// zone and request in the record's order, each read as a named one is. Each name's side is read by
/// partner_side for this request (a request partner joined or gone, holding this request's own work, or holding a
/// commit whose trailers cannot be read, is read as its zone's tip), and a side the zone tip already holds is dropped
/// (read_sides); each request partner read as its zone's tip is answered in `as_zone`. With no partners recorded and
/// no side left it is join recording `base` as the base before (join_recording), its answer Plain. Otherwise it reads
/// the request tip and decides (decide_base_join): a request tip already in the zone answers Plain(Joined) and moves
/// nothing. The sides read are the recorded partners, zone unmoved: the request's commits after the base are replayed
/// onto the zone tip (never a fast-forward through the merge) and, clean, one op moves the zone ref and the request
/// ref to the replayed tip: ZoneJoined. The zone ref is protected by "join", so a zone moved since it was read is
/// refused with nothing moved (zone_joined). Anything else:
/// the partner merge is made from the zone tip and the sides read (a conflict is PartnersConflicted, nothing moved,
/// no state) and the request's commits after the base are replayed onto it; clean, one op moves the request ref:
/// Rebased with the new base. A conflicted replay pauses as join does and answers Plain(Conflicted); the state keeps
/// the base the request sits on once resolved: the zone tip with no partners when replayed onto the unchanged zone,
/// the new merge and its kept partners after a remerge. The completing resolve_on_base hands that base back, and the
/// state keeps `base` as its base before. Each op that moves the request ref records base_values(`base`, the base
/// after: the zone tip with no partners, or the new merge and its partners). Ops name `actor`; a done record already
/// holding an op's key is OpRepeated.
pub fn join_on_base_with(
    git: &Git,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    names: &[PartnerName],
    actor: &str,
) -> Result<BaseJoinWith, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip = git
        .read_ref(&zone_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::ZoneMissing(zone_ref.clone()))?;
    // A request ref outside refs/heads/req/<zone>/ names no joining request, and both other whys need one: only
    // `joined or gone` applies.
    let joining = request_ref.strip_prefix(&format!("refs/heads/req/{zone}/")).map(|request| Joining {
        zone: zone.to_string(),
        request: request.to_string(),
        zone_tip: zone_tip.clone(),
    });
    let names: Cow<[PartnerName]> = if names.is_empty() {
        Cow::Owned(
            base.partners
                .iter()
                .map(|partner| PartnerName { zone: partner.zone.clone(), request: partner.request.clone() })
                .collect(),
        )
    } else {
        Cow::Borrowed(names)
    };
    let (current, as_zone) = read_sides(git, &names, &zone_tip, joining.as_ref())?;
    if base.partners.is_empty() && current.is_empty() {
        let answer = join_recording(git, folder, zone, request_ref, actor, Some(base)).map(BaseJoinAnswer::Plain)?;
        return Ok(BaseJoinWith { answer, as_zone });
    }
    let request_tip = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let read = BaseJoinRead {
        request_in_zone: git.is_ancestor(&request_tip, &zone_tip).map_err(JoinRunError::Git)?,
        zone_tip,
        base: base.base.clone(),
        base_parents: git.commit_info(&base.base).map_err(JoinRunError::Git)?.parents,
        recorded: base.partners.clone(),
        current,
    };
    let answer = match decide_base_join(&read) {
        BaseJoinDecision::Joined => BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref, request_tip }),
        BaseJoinDecision::ReplayOntoZone { base: from_base, onto } => {
            let on_zone = RequestBase { base: onto.clone(), partners: vec![] };
            match replayed(git, &from_base, request_ref, &request_tip, &onto, &on_zone, base)? {
                AfterReplayStep::Rebase { from, to } => zone_joined(git, zone_ref, onto, request_ref, from, to, base, actor)?,
                AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, folder, state)?),
            }
        }
        BaseJoinDecision::Remerge => {
            match make_partner_merge(git, &read.zone_tip, &read.current).map_err(JoinRunError::Replay)? {
                PartnerMerge::Conflicted { zone, files } => BaseJoinAnswer::PartnersConflicted { zone, files },
                PartnerMerge::Merged(new) => {
                    match replayed(git, &base.base, request_ref, &request_tip, &new.base, &new, base)? {
                        AfterReplayStep::Rebase { from, to } => rebased(git, request_ref, from, to, base, new, actor)?,
                        AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, folder, state)?),
                    }
                }
            }
        }
    };
    Ok(BaseJoinWith { answer, as_zone })
}

/// Replays the request's commits after `from_base` onto `onto` and takes the step after it, a pause keeping `keep`
/// as its base and `before` as its base before.
fn replayed(
    git: &Git,
    from_base: &Oid,
    request_ref: &str,
    request_tip: &Oid,
    onto: &Oid,
    keep: &RequestBase,
    before: &RequestBase,
) -> Result<AfterReplayStep, JoinRunError> {
    let result = replay(git, from_base, request_ref, onto).map_err(JoinRunError::Replay)?;
    Ok(after_replay(request_ref, request_tip, onto, &[], Some(keep), Some(before), result))
}
