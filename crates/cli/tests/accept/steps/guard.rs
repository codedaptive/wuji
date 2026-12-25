use super::{Gate, StepSpec};

pub const GUARD: StepSpec = StepSpec {
    number: 2,
    title: "the guard",
    order: "ACCEPT-2",
    gate: Gate::Always,
    body: Some(crate::guard::run_guard),
    world: crate::world::World::new,
    fixture_failed: None,
};
