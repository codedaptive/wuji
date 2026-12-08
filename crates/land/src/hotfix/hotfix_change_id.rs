//! hotfix_change_id: the one change ID a hotfix's push intent and ops carry (SPEC-land 11: the hotfix's
//! Wuji-Change-Id when it carries one).
//! No unit test: it reads the message's trailers through git. Covered by tests/hotfix_zit: publishing.rs
//! hotfix_trailer_change_id_is_used_for_push_and_publish (a hotfix with a trailer: its ID on the push intent and the
//! publish-hotfix op) and hotfix_pushes_evidence_and_moves_both_branches_in_one_op (a hotfix with no trailer through
//! both ops; the fresh ID is not compared).

use crate::landing::PublishError;
use crate::squash::SquashError;
use gitio::Git;
use oplog::{new_change_id, read_wuji_trailers, ChangeId};

/// The Wuji-Change-Id trailer of the hotfix's `message` when it carries one; else one fresh change ID, drawn once
/// per run and written nowhere but the op log. Unreadable trailers are Squash(Trailers), and no random source
/// Squash(ChangeId), so PublishError keeps its variants.
pub(crate) fn hotfix_change_id(git: &Git, message: &str) -> Result<ChangeId, PublishError> {
    let trailers = read_wuji_trailers(git, message).map_err(|e| PublishError::Squash(SquashError::Trailers(e)))?;
    match trailers.change_id {
        Some(change_id) => Ok(change_id),
        None => new_change_id().map_err(|e| PublishError::Squash(SquashError::ChangeId(e))),
    }
}
