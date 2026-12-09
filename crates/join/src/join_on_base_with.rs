//! join_on_base_with: joins a request made on a base to its zone, merging with the partners named, or, with none
//! named, with the record's own partners, as join_on_base, with no receipts. It takes no lock: the caller holds
//! join-<zone> and has run recover.
//! No unit test: it is join_on_base_with_settling with a matcher that matches nothing, which runs git, applies ops
//! and, through pause, writes real files; decide_base_join_tests covers its decision, decide_partner_side_tests the
//! sides it reads, zone_request_op_tests and rebase_op_tests its ops, after_replay_tests the paused state it keeps. tests/partner_base covers it in a throwaway repository, through
//! join_on_base and directly: partner_side.rs a request partner holding the joining request's own work merged as its
//! zone's tip, answered in as_zone, whose join keeps every own commit, and a partner named for a record with none
//! rebasing the request onto their merge; empty_names.rs empty names joining as join_on_base, the record's partners
//! kept: an unchanged zone and partners answer ZoneJoined, and a moved partner Rebased onto a new merge that keeps
//! it; the rest of tests/partner_base the paths join_on_base takes.

use crate::join_on_base_with_settling::join_on_base_with_settling;
use crate::receipts::Receipts;
use crate::{BaseJoinWith, JoinRunError, PartnerName, RequestBase};
use gitio::Git;
use std::path::Path;

/// join_on_base_with_settling with no receipts: nothing settles, so the answer is the join alone.
pub fn join_on_base_with(
    git: &Git,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    names: &[PartnerName],
    actor: &str,
) -> Result<BaseJoinWith, JoinRunError> {
    join_on_base_with_settling(git, folder, zone, request_ref, base, names, actor, &Receipts(&|_: &Path| false))
        .map(|settled| settled.answer)
}
