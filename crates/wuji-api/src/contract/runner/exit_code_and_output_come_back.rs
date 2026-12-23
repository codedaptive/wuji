use crate::contract::RunnerOwner;
use std::time::Duration;
use wuji_types::ChildExit;

pub fn exit_code_and_output_come_back<O: RunnerOwner>(make: impl Fn() -> O) {
    let owner = make();
    let (program, argv) = owner.exits_with(3, "oops");
    match owner.runner().run(&program, &argv, owner.folder(), Duration::from_secs(30)).unwrap() {
        ChildExit::Exited { code, stderr } => {
            assert_eq!(code, Some(3));
            assert_eq!(stderr, b"oops");
        }
        other => panic!("expected exit, got {other:?}"),
    }
}
