//! The validation group: tests that wait on a real limit.
//! Run with `make zone-test-one DIR=crates/snapshot/tests/validation`, which builds it in release.
// Unix only: the support helpers this target uses run /bin/sh scripts, FIFOs and `kill`.
#[cfg(unix)]
#[path = "../support/mod.rs"]
mod support;
// Unix only: a /bin/sh formatter script blocked on a FIFO (mkfifo) and `kill` of a process.
#[cfg(unix)]
mod formatter_timeout;
