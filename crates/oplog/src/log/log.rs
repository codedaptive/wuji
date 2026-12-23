use wuji_api::OplogStore;

pub struct Log<'a, G: ?Sized> {
    pub(super) git: &'a G,
    pub(super) store: OplogStore<'a>,
}
