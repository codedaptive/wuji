use super::{Gate, StepBody};
use crate::report::Checks;
use crate::world::World;

#[derive(Debug, Clone, Copy)]
pub struct StepSpec {
    pub number: u8,
    pub title: &'static str,
    pub order: &'static str,
    pub gate: Gate,
    pub body: Option<StepBody>,
    pub world: fn() -> std::io::Result<World>,
    pub fixture_failed: Option<fn(&mut Checks)>,
}
