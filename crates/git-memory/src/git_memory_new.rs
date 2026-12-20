use crate::{store::Store, GitMemory};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

impl GitMemory {
    pub fn new(top: impl Into<PathBuf>) -> GitMemory {
        let top = top.into();
        let store = Store { head: "refs/heads/main".into(), ..Store::default() };
        GitMemory { folder: top.clone(), top, store: Arc::new(Mutex::new(store)) }
    }
}
