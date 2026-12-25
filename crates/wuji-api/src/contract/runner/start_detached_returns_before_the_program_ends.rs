use crate::contract::RunnerOwner;

pub fn start_detached_returns_before_the_program_ends<O: RunnerOwner>(make: impl Fn() -> O) {
    let owner = make();
    let marker = owner.folder().join("detached-finished");
    let (program, argv) = owner.sleeps_then_marks(30, &marker);
    owner.runner().start_detached(&program, &argv, owner.folder()).unwrap();
    assert!(!marker.exists());
}
