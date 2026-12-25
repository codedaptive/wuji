use crate::Memory;
use wuji_api::OplogStore;

impl Memory {
    pub fn store(&self) -> OplogStore<'_> {
        OplogStore {
            log: self,
            locks: self,
            pids: self,
            process: self,
            clock: self,
            entropy: self,
            old_folder_left: None,
        }
    }
}
