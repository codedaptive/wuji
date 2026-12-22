use crate::store::Store;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct GitMemory {
    pub(crate) folder: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) store: Arc<Mutex<Store>>,
}
