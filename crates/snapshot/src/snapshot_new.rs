use crate::snapshot::Snapshot;
use wuji_api::FileSystem;

impl<'a, G: ?Sized, L: ?Sized, R: ?Sized> Snapshot<'a, G, L, R> {
    pub fn new(git: &'a G, log: &'a L, fs: &'a dyn FileSystem, runner: &'a R) -> Self {
        Self { git, log, fs, runner }
    }
}
