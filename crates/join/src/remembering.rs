use wuji_api::FileSystem;

#[derive(Clone, Copy)]
pub(crate) enum Remembering<'a> {
    On(&'a dyn FileSystem),
    Off,
}
