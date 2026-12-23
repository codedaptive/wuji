use crate::contract::RunnerOwner;
use std::time::Duration;
use wuji_types::ChildExit;

pub fn past_its_limit_is_ended_as_a_timeout<O: RunnerOwner>(make: impl Fn() -> O) {
    let owner = make();
    let limit = Duration::from_millis(200);
    let (program, argv) = owner.runs_past(limit);
    match owner.runner().run(&program, &argv, owner.folder(), limit).unwrap() {
        ChildExit::TimedOut { limit: elapsed_limit, .. } => assert_eq!(elapsed_limit, limit),
        other => panic!("expected timeout, got {other:?}"),
    }
}
