use crate::contract::RunnerOwner;
use wuji_types::ChildEnd;

pub fn run_attached_passes_input_and_returns_the_code<O: RunnerOwner>(make: impl Fn() -> O) {
    let owner = make();
    let (program, argv) = owner.exits_with_input();
    assert_eq!(
        owner.runner().run_attached(&program, &argv, owner.folder(), Some(b"7\n")).unwrap(),
        ChildEnd::Code(7),
    );
}
