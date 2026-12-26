use crate::{folder_head::FolderHead, folder_state::FolderState, store::Store, GitMemory};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use wuji_types::Version;

impl GitMemory {
    pub fn new(top: impl Into<PathBuf>) -> GitMemory {
        let top = top.into();
        let store = Store {
            version: Version::FLOOR,
            keep_emptied: false,
            bare: false,
            objects: Default::default(),
            refs: Default::default(),
            folders: [(top.clone(), FolderState {
                admin: None,
                head: FolderHead::Branch("refs/heads/main".into()),
                index: None,
                sparse: None,
                ignored: Vec::new(),
                unmerged: Vec::new(),
                pins: Vec::new(),
            })].into(),
            remotes: Default::default(),
            failures: Vec::new(),
            ref_moves: Vec::new(),
            labels: Vec::new(),
            replay_unavailable: false,
            unreadable_answer: None,
            commit_refusal: None,
        };
        GitMemory { files: None, folder: top.clone(), top, store: Arc::new(Mutex::new(store)) }
    }
}
