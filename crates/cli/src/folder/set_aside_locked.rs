use wuji_system::System;
use std::path::Path;

use folders::{finish_set_aside, SetAside};
use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::set_aside_answer;
use crate::lock::locked_act_waiting;
use crate::report::Report;

#[allow(clippy::too_many_arguments)]
pub fn set_aside_locked(
    git: &Git,
    common: &Path,
    lock: &LockName,
    key: &str,
    wait: std::time::Duration,
    verb: &str,
    as_list: bool,
    act: impl FnOnce() -> Result<(Report, Vec<SetAside>), Report>,
) -> Report {
    let mut set_aside = Vec::new();
    let mut acted = None;
    let done = locked_act_waiting(git, common, lock, key, wait, &KillPidProbe, verb, None, || {
        let (report, folders) = act()?;
        set_aside = folders;
        acted = Some(report.clone());
        Ok(report)
    });
    set_aside_answer(done, acted, &set_aside, as_list, |set_aside| finish_set_aside(&System, set_aside))
}
