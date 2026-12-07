#[path = "commit_files_zit/fixture.rs"]
mod fixture;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "support/require_none.rs"]
mod require_none;
#[path = "support/require_evidence_done.rs"]
mod require_evidence_done;
#[path = "support/require_publish_done.rs"]
mod require_publish_done;
#[path = "commit_files_zit/committing.rs"]
mod committing;
#[path = "commit_files_zit/refusals.rs"]
mod refusals;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[path = "commit_files_zit/kills.rs"]
mod kills;
#[path = "commit_files_zit/commit_hooks.rs"]
mod commit_hooks;
