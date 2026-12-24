use crate::snapshot::Snapshot;
use wuji_api::FileSystem;

impl<'a, G: ?Sized> Snapshot<'a, G> {
    pub fn new(git: &'a G, fs: &'a dyn FileSystem) -> Self {
        Self { git, fs }
    }
}
