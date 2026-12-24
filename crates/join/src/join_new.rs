use crate::Join;
use wuji_api::FileSystem;

impl<'a, G: ?Sized> Join<'a, G> {
    pub fn new(git: &'a G, fs: &'a dyn FileSystem) -> Self {
        Self { git, fs }
    }
}
