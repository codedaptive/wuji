//! join_on_base_with_settling: joins a request made on a base to its zone, merging with the partners named or the
//! record's own, settling the conflicted receipt paths of its partner merge and its replay. It takes no lock: the
//! caller holds join-<zone> and has run recover.
//! No unit test: it runs git, applies ops and, through pause, writes real files; decide_base_join_tests covers its
//! decision, decide_partner_side_tests the sides it reads, zone_request_op_tests and rebase_op_tests its ops,
//! after_replay_tests the paused state it keeps. tests/partner_base covers it in a throwaway repository with a matcher
//! that matches nothing. With empty names: an unchanged base joins the request's own commits to the zone by one op
//! and a repeat answers Plain(Joined); a moved partner rebases the request onto a new partner merge, or is refused as
//! PartnersConflicted with nothing moved; a replay conflict pauses keeping the new base, which resolve_on_base hands
//! back; a replay conflict onto the unchanged zone pauses keeping the zone tip with no partners, which resolve_on_base
//! hands back; no partners answers join's own answer. partner_side.rs: a request partner holding the joining
//! request's own work merged as its zone's tip, answered in as_zone, whose join keeps every own commit, and a partner
//! named for a record with none rebasing the request onto their merge. empty_names.rs: empty names keep the record's
//! partners; an unchanged zone and partners answer ZoneJoined, and a moved partner Rebased onto a new merge that
//! keeps it. recorded_base.rs: the base before and after each op records, plain, remerged and onto the unchanged
//! zone. racing_zone_move.rs: a zone moved sideways since it was read, refused as Protected with nothing logged.

use crate::after_replay_step::AfterReplayStep;
use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::decide_base_join::decide_base_join;
use crate::join_recording::join_recording;
use crate::pause::pause;
use crate::read_sides::read_sides;
use crate::receipts::Receipts;
use crate::remerged::remerged;
use crate::replayed_step::replayed_step;
use crate::settled::Settled;
use crate::zone_joined::zone_joined;
use crate::{BaseJoinAnswer, BaseJoinWith, JoinAnswer, JoinRunError, Joining, PartnerName, RequestBase};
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
/// refused with nothing moved (zone_joined). Anything else (remerged): the partner merge is made from the zone tip
/// and the sides read (make_partner_merge_settling; a conflict left after settling is PartnersConflicted, nothing
/// moved, no state) and the request's commits after the base are replayed onto it; clean, one op moves the request
/// ref: Rebased with the new base. Every merge, partner merge and replay alike, first settles its conflicted paths
/// `receipts` matches to the side it merges onto. A replay with conflicted paths left pauses as join does and answers Plain(Conflicted); the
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
            let remerged = remerged(git, folder, request_ref, &request_tip, base, &read, actor, receipts)?;
            (remerged.answer, remerged.settled)
        }
    };
    Ok(Settled { answer: BaseJoinWith { answer, as_zone }, settled })
}
