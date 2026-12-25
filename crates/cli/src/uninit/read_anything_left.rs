use wuji_system::System;
use gitio::Git;
use wuji_api::{GitFolder, GitRefs};
use wuji_types::HookState;

use super::{failed, is_wuji_ref};
use verbs::report::Report;
use crate::read_listed_record;

pub fn read_anything_left(git: &Git) -> Result<bool, Report> {
    if git.list_refs("refs/").map_err(failed)?.iter().any(|(_, name)| is_wuji_ref(name)) {
        return Ok(true);
    }
    for admin in git.worktree_list().map_err(failed)?.iter().filter_map(|w| w.admin_dir.as_deref()) {
        if read_listed_record(admin).map_err(failed)?.is_some() {
            return Ok(true);
        }
    }
    let guard = land::guard_status(git, &System).map_err(failed)?;
    Ok(guard.reference_transaction == HookState::Wuji || guard.pre_push == HookState::Wuji)
}
