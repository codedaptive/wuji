use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::after_replay_step::AfterReplayStep;
use crate::base_join_decision::BaseJoinDecision;
use crate::base_join_read::BaseJoinRead;
use crate::decide_base_join::decide_base_join;
use crate::join_recording::join_recording;
use crate::partner_first::partner_first;
use crate::pause::pause;
use crate::read_sides::read_sides;
use crate::remerged::remerged;
use crate::replayed_step::replayed_step;
use crate::zone_joined::zone_joined;
use wuji_types::{
    BaseJoinAnswer, BaseJoinWith, JoinAnswer, Joining, PartnerName, RequestBase, JoinRunError, Oid, Receipts, Settled,
};
use std::borrow::Cow;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn join_on_base_with_origin_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    origin_tip: Option<&Oid>,
    names: &[PartnerName],
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BaseJoinWith>, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip = git
        .read_ref(&zone_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::ZoneMissing(zone_ref.clone()))?;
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
    let request_tip = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let request_in_zone = git.is_ancestor(&request_tip, &zone_tip).map_err(JoinRunError::Git)?;
    if !request_in_zone && nothing_of_its_own(git, &base.base, &request_tip)? {
        let answer = BaseJoinWith { answer: BaseJoinAnswer::NothingToJoin { base: base.clone() }, as_zone };
        return Ok(Settled { answer, settled: Vec::new() });
    }
    if base.partners.is_empty() && current.is_empty() {
        let joined = join_recording(git, log, fs, folder, zone, request_ref, actor, Some(base), origin_tip, receipts)?;
        let answer = BaseJoinWith { answer: BaseJoinAnswer::Plain(joined.answer), as_zone };
        return Ok(Settled { answer, settled: joined.settled });
    }
    let read = BaseJoinRead {
        request_in_zone,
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
            let replayed = replayed_step(git, fs, &from_base, request_ref, &request_tip, &onto, &on_zone, base, receipts)?;
            let answer = match replayed.answer {
                AfterReplayStep::Rebase { from, to } => {
                    zone_joined(log, zone_ref, onto, request_ref, from, to, base, actor)?
                }
                AfterReplayStep::Pause(state) => {
                    let partners = partner_first(git, &read.base_parents[0], &read.recorded, &state.files)?;
                    if partners.is_empty() {
                        BaseJoinAnswer::Plain(pause(git, fs, folder, state, vec![])?)
                    } else {
                        BaseJoinAnswer::PartnerFirst { partners }
                    }
                }
            };
            (answer, replayed.settled)
        }
        BaseJoinDecision::Remerge => {
            let remerged = remerged(git, log, fs, folder, request_ref, &request_tip, base, &read, actor, receipts)?;
            (remerged.answer, remerged.settled)
        }
    };
    Ok(Settled { answer: BaseJoinWith { answer, as_zone }, settled })
}

fn nothing_of_its_own<G: ?Sized + GitObjects + GitHistory>(git: &G, base: &Oid, tip: &Oid) -> Result<bool, JoinRunError> {
    let tip_tree = git.commit_info(tip).map_err(JoinRunError::Git)?.tree;
    let base_tree = git.commit_info(base).map_err(JoinRunError::Git)?.tree;
    Ok(tip_tree == base_tree && !git.rev_list(base, tip).map_err(JoinRunError::Git)?.is_empty())
}
