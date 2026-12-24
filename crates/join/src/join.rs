use wuji_api::FileSystem;

pub struct Join<'a, G: ?Sized> {
    pub(crate) git: &'a G,
    pub(crate) fs: &'a dyn FileSystem,
}
