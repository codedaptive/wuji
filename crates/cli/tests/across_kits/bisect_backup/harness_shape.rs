use super::Harness;
use crate::support::{Fixture, OwnDir, Shape};
use std::path::Path;

pub(super) struct HarnessShape;

impl Shape for HarnessShape {
    type Built = Fixture;
    const MAIN: &'static str = "main";
    fn fresh() -> Fixture { Harness::fresh() }
    fn root(built: &Fixture) -> &Path { &built.root }
    fn open(copy: OwnDir) -> Fixture { Fixture::copied(copy) }
}
