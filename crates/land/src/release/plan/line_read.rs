use super::StoreRead;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LineRead {
    pub stores: Vec<StoreRead>,
}
