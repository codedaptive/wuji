use wuji_api::FileSystem;

pub struct Snapshot<'a, G: ?Sized> {
    pub(crate) git: &'a G,
    pub(crate) fs: &'a dyn FileSystem,
}
