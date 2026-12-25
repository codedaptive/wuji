use wuji_api::FileSystem;

pub struct Join<'a, G: ?Sized, L: ?Sized> {
    pub(crate) git: &'a G,
    pub(crate) log: &'a L,
    pub(crate) fs: &'a dyn FileSystem,
}
