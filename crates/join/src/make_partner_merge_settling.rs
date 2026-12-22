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
