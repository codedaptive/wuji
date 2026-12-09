//! make_partner_merge: merges a zone tip with its partners' tips into one commit, the base a request is made on,
//! with no receipts.
//! No unit test: it is make_partner_merge_settling with a matcher that matches nothing; make_partner_merge_settling's
//! header lists the tests that cover it.

use crate::make_partner_merge_settling::make_partner_merge_settling;
use crate::partner::Partner;
use crate::partner_merge::PartnerMerge;
use crate::receipts::Receipts;
use crate::JoinError;
use gitio::{Git, Oid};
use std::path::Path;

/// make_partner_merge_settling with no receipts: nothing settles, so the first merge with a conflicted path answers
/// Conflicted naming that partner and all its conflicted paths.
pub fn make_partner_merge(git: &Git, zone_tip: &Oid, partners: &[Partner]) -> Result<PartnerMerge, JoinError> {
    make_partner_merge_settling(git, zone_tip, partners, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
