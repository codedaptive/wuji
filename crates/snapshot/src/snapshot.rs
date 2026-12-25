use wuji_api::FileSystem;

pub struct Snapshot<'a, G: ?Sized, L: ?Sized, R: ?Sized> {
    pub(crate) git: &'a G,
    pub(crate) log: &'a L,
    pub(crate) fs: &'a dyn FileSystem,
    pub(crate) runner: &'a R,
}
