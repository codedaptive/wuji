use crate::Files;
use wuji_api::OplogStore;

impl Files {
    pub fn store(&self) -> OplogStore<'_> {
        OplogStore {
            log: &self.log,
            locks: &self.locks,
            pids: &self.pids,
            process: &self.process,
            clock: &self.clock,
            entropy: &self.entropy,
            old_folder_left: self.old_folder.as_deref(),
        }
    }
}
