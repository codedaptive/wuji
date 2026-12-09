//! join_on_base_with_settling: join_on_base_with, settling the conflicted receipt paths of its partner merge and its
//! replay. It takes no lock: the caller holds join-<zone> and has run recover.
//! No unit test: join_on_base_with's header lists the tests of its decisions and the integration cases.

use crate::after_replay_step::AfterReplayStep;
use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::decide_base_join::decide_base_join;
use crate::join_recording::join_recording;
use crate::make_partner_merge_settling::make_partner_merge_settling;
use crate::pause::pause;
use crate::read_sides::read_sides;
use crate::rebased::rebased;
use crate::receipts::Receipts;
use crate::replayed_step::replayed_step;
use crate::settled::Settled;
use crate::zone_joined::zone_joined;
use crate::{BaseJoinAnswer, BaseJoinWith, JoinAnswer, JoinRunError, Joining, PartnerMerge, PartnerName, RequestBase};
use gitio::Git;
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
/// refused with nothing moved (zone_joined). Anything else: the partner merge is made from the zone tip and the sides
/// read (make_partner_merge_settling; a conflict left after settling is PartnersConflicted, nothing moved, no state)
/// and the request's commits after the base are replayed onto it; clean, one op moves the request ref: Rebased with
/// the new base. Every merge, partner merge and replay alike, first settles its conflicted paths `receipts` matches to
/// the side it merges onto. A replay with conflicted paths left pauses as join does and answers Plain(Conflicted); the
/// state keeps the base the request sits on once resolved: the zone tip with no partners when replayed onto the
/// unchanged zone, the new merge and its kept partners after a remerge. The completing resolve_on_base hands that base
/// back, and the state keeps `base` as its base before. Each op that moves the request ref records
/// base_values(`base`, the base after: the zone tip with no partners, or the new merge and its partners). Ops name
/// `actor`; a done record already holding an op's key is OpRepeated. The answer lists the paths settled by the
/// partner merge then the replay, each once, in the order first settled.
#[allow(clippy::too_many_arguments)] // eight inputs, each a distinct fact of the join the caller asks for
pub fn join_on_base_with_settling(
    git: &Git,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    names: &[PartnerName],
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BaseJoinWith>, JoinRunError> {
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
        let joined = join_recording(git, folder, zone, request_ref, actor, Some(base), receipts)?;
        let answer = BaseJoinWith { answer: BaseJoinAnswer::Plain(joined.answer), as_zone };
        return Ok(Settled { answer, settled: joined.settled });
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
    let (answer, settled) = match decide_base_join(&read) {
        BaseJoinDecision::Joined => (BaseJoinAnswer::Plain(JoinAnswer::Joined { zone_ref, request_tip }), Vec::new()),
        BaseJoinDecision::ReplayOntoZone { base: from_base, onto } => {
            let on_zone = RequestBase { base: onto.clone(), partners: vec![] };
            let replayed = replayed_step(git, &from_base, request_ref, &request_tip, &onto, &on_zone, base, receipts)?;
            let answer = match replayed.answer {
                AfterReplayStep::Rebase { from, to } => {
                    zone_joined(git, zone_ref, onto, request_ref, from, to, base, actor)?
                }
                AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, folder, state)?),
            };
            (answer, replayed.settled)
        }
        BaseJoinDecision::Remerge => {
            let merged = make_partner_merge_settling(git, &read.zone_tip, &read.current, receipts)
                .map_err(JoinRunError::Replay)?;
            let mut settled = merged.settled;
            let answer = match merged.answer {
                PartnerMerge::Conflicted { zone, files } => BaseJoinAnswer::PartnersConflicted { zone, files },
                PartnerMerge::Merged(new) => {
                    let replayed =
                        replayed_step(git, &base.base, request_ref, &request_tip, &new.base, &new, base, receipts)?;
                    for path in replayed.settled {
                        if !settled.contains(&path) {
                            settled.push(path);
                        }
                    }
                    match replayed.answer {
                        AfterReplayStep::Rebase { from, to } => rebased(git, request_ref, from, to, base, new, actor)?,
                        AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, folder, state)?),
                    }
                }
            };
            (answer, settled)
        }
    };
    Ok(Settled { answer: BaseJoinWith { answer, as_zone }, settled })
}
