//! make_partner_merge_settling: merges a zone tip with its partners' tips into one commit, the base a request is
//! made on, settling each merge's conflicted receipt paths to the requester's zone.
//! The fake checks the source of receipts when a later partner conflicts. tests/partner_base covers it in a throwaway repository:
//! partner_merge_is_deterministic_and_omits_ancestors (two runs give the same commit, parents in order, the zone
//! tip's author as author and committer, the merged tree, partners already in the zone dropped, none left answering
//! the zone tip) and partner_merge_conflict_refuses_without_moving_refs_or_writing_state. tests/receipts/partners.rs
//! covers its settling with a matcher: make_partner_merge_zone_then_p1_p2, make_partner_merge_zone_then_p2_p1 and
//! make_partner_merge_restores_zone_after_clean_first_partner.

use crate::accumulate_paths::accumulate_paths;
use crate::check_onto::check_onto;
use crate::partner::Partner;
use crate::partner_merge::PartnerMerge;
use crate::receipts::Receipts;
use crate::request_base::RequestBase;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::JoinError;
use gitio::{Git, MergeTreeOutcome, Oid};
use std::iter::once;

/// Checks `zone_tip` exists first (OntoMissing), since every merge reads its merge attributes from it. Drops each
/// partner whose tip is already in the zone (an ancestor of `zone_tip`, or equal); with none left it answers
/// `zone_tip` itself and an empty partner list. Otherwise merges the kept partners into the zone tip one by one in
/// the order given, each merge chained on a commit of the one before. Each merge's conflicted paths `receipts`
/// matches take the entry of the requester's zone (or none where it has none) (settle_in); the first merge with
/// conflicted paths left answers Conflicted naming that partner and only those paths. The last merged tree is
/// committed with parents `zone_tip` then the kept tips in order. Every commit takes the zone tip's author as author
/// and committer, and a message built from the ids and zone names alone, so the same inputs always give the same
/// commit. The answer lists the paths settled across the merges, each once, in the order first settled. Writes
/// objects; moves no ref and writes no state.
pub fn make_partner_merge_settling(
    git: &Git,
    zone_tip: &Oid,
    partners: &[Partner],
    receipts: &Receipts,
) -> Result<Settled<PartnerMerge>, JoinError> {
    check_onto(git, zone_tip)?;
    let mut kept = Vec::new();
    for partner in partners {
        if !git.is_ancestor(&partner.tip, zone_tip)? {
            kept.push(partner.clone());
        }
    }
    let author = git.commit_info(zone_tip)?.author;
    let message = merge_message(zone_tip, &kept);
    let mut running = zone_tip.clone();
    let mut settled = Vec::new();
    for (index, partner) in kept.iter().enumerate() {
        let merged = merge_partner_in(git, zone_tip, &running, &partner.tip, receipts)?;
        settled = accumulate_paths(&settled, &merged.settled);
        let tree = match merged.answer {
            MergeTreeOutcome::Clean(tree) => tree,
            MergeTreeOutcome::Conflicted { files, .. } => {
                return Ok(Settled { answer: PartnerMerge::Conflicted { zone: partner.zone.clone(), files }, settled })
            }
        };
        let parents = if index + 1 < kept.len() {
            vec![running, partner.tip.clone()]
        } else {
            once(zone_tip.clone()).chain(kept.iter().map(|kept| kept.tip.clone())).collect()
        };
        running = git.commit_tree(&tree, &parents, &message, Some(&author), Some(&author))?;
    }
    Ok(Settled { answer: PartnerMerge::Merged(RequestBase { base: running, partners: kept }), settled })
}

/// Earlier partners contribute work to the running merge, but never supply the requester's receipt conflict answer.
fn merge_partner_in(
    git: &impl crate::replay_git::ReplayGit,
    zone_tip: &Oid,
    running: &Oid,
    partner: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    settle_in(git, zone_tip, git.merge_tree(zone_tip, None, running, partner)?, receipts)
}

/// `wuji partner merge onto <zone_tip>`, a blank line, then `partner <zone> <tip>` for each kept partner in order.
fn merge_message(zone_tip: &Oid, kept: &[Partner]) -> String {
    let lines: String = kept.iter().map(|partner| format!("partner {} {}\n", partner.zone, partner.tip)).collect();
    format!("wuji partner merge onto {zone_tip}\n\n{lines}")
}

#[cfg(test)]
#[path = "make_partner_merge_settling_tests.rs"]
mod tests;
