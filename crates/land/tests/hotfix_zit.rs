// codechi:test zut
//! Hotfix publishing and replay within the land zone, using throwaway repositories; after_hotfix.rs covers
//! after_hotfix_settling with no receipts and the receipts it settles per zone; pausing covers replay pauses.

#[path = "hotfix_zit/fixture.rs"]
mod fixture;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "support/require_none.rs"]
mod require_none;
#[path = "hotfix_zit/publishing.rs"]
mod publishing;
#[path = "hotfix_zit/guarded_origin.rs"]
mod guarded_origin;
#[path = "support/guarded_origin.rs"]
mod guarded_origin_support;
#[cfg(unix)]
#[path = "support/hold_origin_land.rs"]
mod hold_origin_land;
#[path = "support/non_bare_origin.rs"]
mod non_bare_origin;
#[path = "support/repo_snapshot.rs"]
mod repo_snapshot;
#[path = "support/snapshot.rs"]
mod snapshot;
#[path = "hotfix_zit/batch.rs"]
mod batch;
#[path = "hotfix_zit/refusals.rs"]
mod refusals;
#[path = "hotfix_zit/intents.rs"]
mod intents;
#[path = "hotfix_zit/moved_remote.rs"]
mod moved_remote;
#[path = "hotfix_zit/judged_remote.rs"]
mod judged_remote;
#[cfg(unix)]
#[path = "support/push_close_lock.rs"]
mod push_close_lock;
#[cfg(unix)]
#[path = "hotfix_zit/kills.rs"]
mod kills;
#[path = "hotfix_zit/pausing.rs"]
mod pausing;
#[path = "hotfix_zit/after_hotfix.rs"]
mod after_hotfix;
