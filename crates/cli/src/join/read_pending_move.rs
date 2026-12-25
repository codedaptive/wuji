use std::path::Path;

use folders::RecordedBase;
use gitio::Git;

use super::{find_pending_move, pending_base, PendingMove};

/// A pending move with pending_base's answer for it.
type WithBase = (PendingMove, Result<Option<RecordedBase>, String>);

pub fn read_pending_move(git: &Git, common: &Path, request_ref: &str) -> Result<Option<WithBase>, String> {
    let records = crate::read_local_valued_log(common).map_err(|error| error.to_string())?;
    let branch_at = git.read_ref(request_ref).map_err(|error| error.to_string())?;
    Ok(find_pending_move(&records, request_ref, branch_at.as_ref()).map(|pending| {
        let base = pending_base(&records, &pending);
        (pending, base)
    }))
}
