use wuji_api::{FileSystem, Runner};

pub struct Land<'a, G: ?Sized, L, G2: ?Sized, L2, J: ?Sized, S: ?Sized> {
    pub(crate) git: &'a G,
    pub(crate) log: &'a L,
    pub(crate) origin: Option<(&'a G2, &'a L2)>,
    pub(crate) join: &'a J,
    pub(crate) snapshot: &'a S,
    pub(crate) fs: &'a dyn FileSystem,
    pub(crate) runner: &'a dyn Runner,
}
