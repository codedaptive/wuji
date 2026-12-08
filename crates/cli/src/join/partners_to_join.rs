//! partners_to_join: the partners a `ccwuji join` merges with (SPEC-cli 03, SPEC-join WO-join-6). Tested by
//! partners_to_join_tests.rs.

use ::join::PartnerName;
use folders::RecordedBase;

/// The `--with` names when any were given; else the record's partners in their order, each with its request kept.
/// Empty only for a record with no partners and no `--with`: the plain join.
pub(crate) fn partners_to_join(with: &[PartnerName], recorded: &RecordedBase) -> Vec<PartnerName> {
    if !with.is_empty() {
        return with.to_vec();
    }
    recorded
        .partners
        .iter()
        .map(|partner| PartnerName { zone: partner.zone.clone(), request: partner.request.clone() })
        .collect()
}
