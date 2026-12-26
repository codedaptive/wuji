use super::{Fixture, OwnDir, Shape};
use std::path::Path;

pub(super) struct PlainShape;

impl Shape for PlainShape {
    type Built = Fixture;
    const MAIN: &'static str = "main";
    fn fresh() -> Fixture { Fixture::plain_fresh() }
    fn root(built: &Fixture) -> &Path { &built.root }
    fn open(copy: OwnDir) -> Fixture {
        let main = copy.0.join("main");
        Fixture { request: main.clone(), zone: main, ..Fixture::copied(copy) }
    }
}
