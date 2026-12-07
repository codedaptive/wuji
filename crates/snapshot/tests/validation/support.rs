//! The validation target's support: only the shared helpers in `tests/support/` that formatter_timeout uses.
#[path = "../support/fixture.rs"]
mod fixture;
#[path = "../support/fixture_new.rs"]
mod fixture_new;
#[path = "../support/fixture_drop.rs"]
mod fixture_drop;
#[path = "../support/fixture_target.rs"]
mod fixture_target;
#[path = "../support/run.rs"]
mod run;
#[path = "../support/run_with_input.rs"]
mod run_with_input;
#[path = "../support/write.rs"]
mod write;
#[path = "../support/blob.rs"]
mod blob;
#[path = "../support/assert_snapshot_written.rs"]
mod assert_snapshot_written;
// Unix only: releases FIFOs, which Windows does not have.
#[cfg(unix)]
#[path = "../support/fifo_hang_guard.rs"]
mod fifo_hang_guard;
// Unix only: reads the pid of a /bin/sh formatter script, which its callers run on Unix only.
#[cfg(unix)]
#[path = "../support/formatter_pid.rs"]
mod formatter_pid;
// Unix only: stops a formatter with `kill` and KillPidProbe.
#[cfg(unix)]
#[path = "../support/stop_formatter_on_drop.rs"]
mod stop_formatter_on_drop;

// Used by formatter_timeout.
pub use assert_snapshot_written::assert_snapshot_written;
pub use blob::blob;
pub use fixture::Fixture;
pub use write::write;
// Unix only: FIFOs, which Windows does not have.
#[cfg(unix)]
pub use fifo_hang_guard::fifo_hang_guard;
// Unix only: reads the pid of a /bin/sh formatter script, which its callers run on Unix only.
#[cfg(unix)]
pub use formatter_pid::formatter_pid;
// Unix only: stops a formatter with `kill` and KillPidProbe.
#[cfg(unix)]
pub use stop_formatter_on_drop::StopFormatterOnDrop;

// The sibling files' other `super::` uses (fixture_new: fixture_target, run; blob: run; run: run_with_input).
pub use fixture_target::fixture_target;
pub use run::run;
pub use run_with_input::run_with_input;
