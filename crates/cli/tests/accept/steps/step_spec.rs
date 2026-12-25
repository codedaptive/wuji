//! A Done step as the drive lists it. Data only: decide_step_tests.rs covers how it is read.

use super::{Gate, StepBody};
use crate::world::World;
#[derive(Debug, Clone, Copy)]
pub struct StepSpec {
    pub number: u8,
    pub title: &'static str,
    pub order: &'static str,
    pub gate: Gate,
    pub body: Option<StepBody>,
    pub world: fn() -> std::io::Result<World>,
}
