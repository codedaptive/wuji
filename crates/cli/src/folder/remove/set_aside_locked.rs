use wuji_system::System;
use std::time::Duration;

use folders::finish_set_aside;
use verbs::lock::locked_two_act_waiting;
use verbs::report::Report;
use wuji_api::LogOps;
use wuji_types::{LockName, SetAside};

use super::set_aside_answer;
use crate::lock::wait_notice;
use crate::moot::note_recovered;

pub fn set_aside_locked<L: LogOps>(
    log: &L,
    locks: (&LockName, Option<&LockName>),
    key: &str,
    wait: Duration,
    verb: &str,
    as_list: bool,
    act: impl FnOnce() -> Result<(Report, Vec<SetAside>), Report>,
) -> Report {
    let mut set_aside = Vec::new();
    let mut acted = None;
    let done = note_recovered(locked_two_act_waiting(log, locks, key, wait, &wait_notice, verb, None, || {
        let (report, folders) = act()?;
        set_aside = folders;
        acted = Some(report.clone());
        Ok(report)
    }));
    set_aside_answer(done, acted, &set_aside, as_list, |set_aside| finish_set_aside(&System, set_aside))
}
