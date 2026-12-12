use crate::{join_on_base_with_origin_settling, BaseJoinWith, JoinRunError, PartnerName, Receipts, RequestBase, Settled};
use gitio::Git;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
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
    join_on_base_with_origin_settling(git, folder, zone, request_ref, base, None, names, actor, receipts)
}
