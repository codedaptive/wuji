//! MOOT-aware CLI integration against throwaway repositories.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod init;
#[cfg(unix)]
mod moot;
#[cfg(unix)]
mod events;
#[cfg(unix)]
mod recovery;
#[cfg(unix)]
mod switches;
