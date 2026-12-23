// codechi:test zut
use super::decide_job_end::decide_job_end;
use super::formatter_wait::FormatterWait::{self, Done, Kill, Wait};
use super::leader_state::LeaderState::{self, ExitedUnreaped, Reaped, Running};

const ROWS: [(LeaderState, bool, FormatterWait, bool); 18] = [
    (Running, false, Wait, false),
    (Running, false, Kill, true),
    (Running, false, Done, false),
    (Running, true, Wait, false),
    (Running, true, Kill, false),
    (Running, true, Done, false),
    (ExitedUnreaped, false, Wait, true),
    (ExitedUnreaped, false, Kill, true),
    (ExitedUnreaped, false, Done, true),
    (ExitedUnreaped, true, Wait, false),
    (ExitedUnreaped, true, Kill, false),
    (ExitedUnreaped, true, Done, false),
    (Reaped, false, Wait, true),
    (Reaped, false, Kill, true),
    (Reaped, false, Done, true),
    (Reaped, true, Wait, false),
    (Reaped, true, Kill, false),
    (Reaped, true, Done, false),
];

#[test]
fn job_is_ended_once_when_the_leader_is_gone_or_at_the_limit() {
    let wrong: Vec<String> = ROWS
        .iter()
        .filter(|&&(leader, job_ended, step, expected)| decide_job_end(leader, job_ended, step) != expected)
        .map(|(leader, job_ended, step, expected)| {
            format!("leader {leader:?}, job_ended {job_ended}, step {step:?}: expected {expected}")
        })
        .collect();
    assert!(wrong.is_empty(), "rows wrong:\n{}", wrong.join("\n"));
}
