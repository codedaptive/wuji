use crate::{store::Store, GitMemory};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use wuji_types::Version;

impl GitMemory {
    pub fn new(top: impl Into<PathBuf>) -> GitMemory {
        let top = top.into();
        let store = Store {
            version: Version::FLOOR,
            objects: Default::default(),
            refs: Default::default(),
            head: "refs/heads/main".into(),
            remotes: Default::default(),
            failures: Vec::new(),
            labels: Vec::new(),
        };
        GitMemory { folder: top.clone(), top, store: Arc::new(Mutex::new(store)) }
    }
}
