use super::{Gate, StepSpec};

pub const KILL: StepSpec = StepSpec {
    number: 3,
    title: "nothing lost, nothing twice",
    order: "ACCEPT-3",
    gate: Gate::Unix { reason: "a SIGKILL of the Wuji process: Windows has no signals" },
    body: Some(crate::kill::run_kill),
    world: crate::world::World::new,
    fixture_failed: None,
};
