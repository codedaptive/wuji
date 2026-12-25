use wuji_api::FileSystem;

pub struct Folders<'a, G: ?Sized, L> {
    pub(super) git: &'a G,
    pub(super) log: &'a L,
    pub(super) fs: &'a dyn FileSystem,
}
