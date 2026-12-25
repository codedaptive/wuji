use crate::Land;
use wuji_api::{FileSystem, Runner};

impl<'a, G: ?Sized, L, G2: ?Sized, L2, J: ?Sized, S: ?Sized> Land<'a, G, L, G2, L2, J, S> {
    pub fn new(
        git: &'a G, log: &'a L, origin: Option<(&'a G2, &'a L2)>, join: &'a J, snapshot: &'a S,
        fs: &'a dyn FileSystem, runner: &'a dyn Runner,
    ) -> Self {
        Self { git, log, origin, join, snapshot, fs, runner }
    }
}
