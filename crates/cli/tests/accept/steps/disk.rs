use super::{Gate, StepSpec};

pub const DISK: StepSpec = StepSpec {
    number: 5,
    title: "disk",
    order: "ACCEPT-5",
    gate: Gate::Env { var: "ACCEPT_MOOT_COPY", meaning: "a copy of a large repository, only on request" },
    body: Some(crate::disk::run_disk),
    world: crate::world::World::new,
    fixture_failed: None,
};
