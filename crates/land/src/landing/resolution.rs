use std::path::PathBuf;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolution {
    pub commit: Oid,
    pub paths: Vec<PathBuf>,
}
