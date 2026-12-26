use super::{Fixture, OwnDir, Shape};
use std::path::Path;

pub(super) struct MainShape;

impl Shape for MainShape {
    type Built = Fixture;
    const MAIN: &'static str = "main";
    fn fresh() -> Fixture { Fixture::fresh() }
    fn root(built: &Fixture) -> &Path { &built.root }
    fn open(copy: OwnDir) -> Fixture { Fixture::copied(copy) }
}
