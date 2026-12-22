use crate::OplogStore;

pub trait StoreOwner {
    fn store(&self) -> OplogStore<'_>;
}
