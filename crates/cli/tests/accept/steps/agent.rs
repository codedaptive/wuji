use super::{Gate, StepSpec};

pub const AGENT: StepSpec = StepSpec {
    number: 4,
    title: "the agent test",
    order: "ACCEPT-4",
    gate: Gate::EnvUnix {
        var: "ACCEPT_AGENT",
        meaning: "the command that runs one agent turn loop (04-agent.md)",
        reason: "the agent runs through sh -c",
    },
    body: Some(crate::agent::run_agent),
    world: crate::world::World::new,
    fixture_failed: None,
};
