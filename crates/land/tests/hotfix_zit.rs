//! Hotfix publishing and replay within the land zone, using throwaway repositories; after_hotfix also covers the
//! receipts settled per zone by after_hotfix_settling.

#[path = "hotfix_zit/fixture.rs"]
mod fixture;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "support/require_none.rs"]
mod require_none;
#[path = "hotfix_zit/publishing.rs"]
mod publishing;
#[path = "hotfix_zit/batch.rs"]
mod batch;
#[path = "hotfix_zit/refusals.rs"]
mod refusals;
#[path = "hotfix_zit/intents.rs"]
mod intents;
#[path = "hotfix_zit/moved_remote.rs"]
mod moved_remote;
#[cfg(unix)]
#[path = "hotfix_zit/kills.rs"]
mod kills;
#[path = "hotfix_zit/after_hotfix.rs"]
mod after_hotfix;
