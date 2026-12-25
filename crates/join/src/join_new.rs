use crate::Join;
use wuji_api::FileSystem;

impl<'a, G: ?Sized, L: ?Sized> Join<'a, G, L> {
    pub fn new(git: &'a G, log: &'a L, fs: &'a dyn FileSystem) -> Self {
        Self { git, log, fs }
    }
}
