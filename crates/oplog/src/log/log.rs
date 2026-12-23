use wuji_api::OplogStore;

#[path = "impl_log_ops.rs"]
mod impl_log_ops;
#[path = "log_new.rs"]
mod log_new;

pub struct Log<'a, G: ?Sized> {
    git: &'a G,
    store: OplogStore<'a>,
}
