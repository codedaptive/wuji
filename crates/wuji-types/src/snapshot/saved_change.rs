#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedChange {
    Added,
    Modified,
    Deleted,
}
