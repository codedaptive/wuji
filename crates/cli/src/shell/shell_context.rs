//! What every verb runs with, once the shell has read it, with the folders-lock bound the binary read.
//! A bare type. Shell API: run_in builds it; the verbs read it. shell/run_in_tests cover how run_in builds it up to
//! the folder read, and the integration test cases listed in shell/run.rs are to exercise the rest.

use std::time::Duration;

use wuji_types::ProtectedRef;

use crate::args::ParsedArgs;
use verbs::config::Config;
use verbs::context::FolderContext;

/// `actor` is who the verb acts as (actor_for). `folder` is Some for agent verbs; `config` is Some for verbs
/// that need it, and `protected` is then built from it (empty otherwise). `folders_wait` is the bound the binary
/// read from WUJI_FOLDERS_WAIT_SECS: every verb that takes the `folders` lock waits up to it for a holder, then
/// refuses busy (exit 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellContext {
    pub args: ParsedArgs,
    pub actor: String,
    pub folder: Option<FolderContext>,
    pub config: Option<Config>,
    pub protected: Vec<ProtectedRef>,
    pub folders_wait: Duration,
}

impl ShellContext {
    pub(crate) fn join_wait(&self) -> Duration {
        self.config.as_ref().map(Config::join_wait).unwrap_or(wuji_types::JOIN_WAIT_DEFAULT)
    }
}
