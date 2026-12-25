use super::{Gate, StepSpec};

pub const FLOW: StepSpec = StepSpec {
    number: 1,
    title: "the flow",
    order: "ACCEPT-1",
    gate: Gate::Always,
    body: Some(crate::flow::run_flow),
    world: crate::world::World::new,
    fixture_failed: None,
};
