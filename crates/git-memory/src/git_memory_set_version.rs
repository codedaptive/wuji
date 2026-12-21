use crate::GitMemory;
use wuji_types::Version;

impl GitMemory {
    pub fn set_version(&self, version: Version) {
        self.lock().version = version;
    }
}
