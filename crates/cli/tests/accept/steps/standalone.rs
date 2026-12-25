use super::{Gate, StepSpec};
use crate::world::World;

pub const STANDALONE: StepSpec = StepSpec {
    number: 6,
    title: "standalone Wuji",
    order: "ACCEPT-6",
    gate: Gate::Always,
    body: Some(crate::standalone::check_standalone),
    world: World::standalone,
    fixture_failed: Some(crate::standalone::fixture_failed),
};
