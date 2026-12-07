//! The validation group: tests that wait on a real limit.
//! Run with `make zone-test-one DIR=crates/snapshot/tests/validation`, which builds it in release.
// Unix only: its one user, formatter_timeout, is Unix only, so on Windows nothing would use it.
#[cfg(unix)]
mod support;
// Unix only: a /bin/sh formatter script blocked on a FIFO (mkfifo) and `kill` of a process.
#[cfg(unix)]
mod formatter_timeout;
