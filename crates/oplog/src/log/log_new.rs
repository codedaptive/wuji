use super::Log;
use wuji_api::OplogStore;

impl<'a, G: ?Sized> Log<'a, G> {
    pub fn new(git: &'a G, store: OplogStore<'a>) -> Self {
        Self { git, store }
    }
}
