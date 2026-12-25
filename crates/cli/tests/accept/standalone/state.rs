use std::path::PathBuf;
use crate::world::World;

pub struct State<'a> {
    pub world: &'a World,
    pub work: PathBuf,
    pub replies: Vec<String>,
}
