use super::Folders;
use wuji_api::FileSystem;

impl<'a, G: ?Sized, L> Folders<'a, G, L> {
    pub fn new(git: &'a G, log: &'a L, fs: &'a dyn FileSystem) -> Self {
        Self { git, log, fs }
    }
}
