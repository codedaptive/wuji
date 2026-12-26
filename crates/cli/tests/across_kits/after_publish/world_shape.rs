use super::fixture::World;
use crate::support::{Fixture, OwnDir, Shape};
use std::path::Path;

pub(super) struct WorldShape;

impl Shape for WorldShape {
    type Built = Fixture;
    const MAIN: &'static str = "main";
    fn fresh() -> Fixture { World::fresh() }
    fn root(built: &Fixture) -> &Path { &built.root }
    fn open(copy: OwnDir) -> Fixture { Fixture::copied(copy) }
}
