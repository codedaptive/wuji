use crate::contract::RunnerOwner;
use wuji_types::ChildEnd;

pub fn run_attached_returns_the_signal<O: RunnerOwner>(make: impl Fn() -> O) {
    let owner = make();
    let (program, argv) = owner.ends_by_signal(9);
    assert_eq!(
        owner.runner().run_attached(&program, &argv, owner.folder(), None).unwrap(),
        ChildEnd::Signal(9),
    );
}
