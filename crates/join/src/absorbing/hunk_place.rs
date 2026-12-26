#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HunkPlace<C> {
    Home(C),
    Left(String),
}
