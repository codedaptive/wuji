use crate::GitMemory;
use wuji_types::OperationLabel;

impl GitMemory {
    pub fn labels(&self) -> Vec<OperationLabel> {
        self.lock().labels.clone()
    }
}
