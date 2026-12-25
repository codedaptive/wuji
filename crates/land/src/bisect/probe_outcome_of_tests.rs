// codechi:test zut
use std::time::Duration;
use wuji_types::{GroupRunEnd, ProbeOutcome};

use super::probe_outcome_of;

#[test]
fn probe_outcome_of_classifies_group_run_ends() {
    let rows = [
        ("pass", GroupRunEnd::Exited { code: Some(0), stderr: "noise".into() }, Ok(ProbeOutcome::Passed)),
        ("failure", GroupRunEnd::Exited { code: Some(1), stderr: String::new() }, Ok(ProbeOutcome::Failed { code: Some(1) })),
        ("negative exit", GroupRunEnd::Exited { code: Some(-3), stderr: String::new() }, Ok(ProbeOutcome::Failed { code: Some(-3) })),
        ("signal", GroupRunEnd::Exited { code: None, stderr: String::new() }, Ok(ProbeOutcome::Failed { code: None })),
        ("timeout", GroupRunEnd::TimedOut { limit: Duration::from_secs(60), stderr: "partial".into() }, Ok(ProbeOutcome::TimedOut { limit: Duration::from_secs(60) })),
        ("spawn error", GroupRunEnd::SpawnFailed { error: "cannot start".into() }, Err("cannot start".into())),
    ];
    for (name, end, expected) in rows {
        assert_eq!(probe_outcome_of(end), expected, "{name}");
    }
}
