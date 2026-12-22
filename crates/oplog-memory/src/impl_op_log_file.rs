use crate::Memory;
use std::path::Path;
use wuji_api::OpLogFile;
use wuji_types::OplogError;

impl OpLogFile for Memory {
    fn path(&self) -> &Path {
        &self.log_path
    }

    fn read(&self) -> Result<Option<Vec<u8>>, OplogError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.log_read.take() {
            return Err(error);
        }
        Ok(state.log.clone())
    }

    fn read_back(&self, visit: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), OplogError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.read_back.take() {
            return Err(error);
        }
        let log = state.log.clone().unwrap_or_default();
        drop(state);
        if log.is_empty() {
            return Ok(());
        }
        let lines = log.strip_suffix(b"\n").unwrap_or(&log);
        for line in lines.rsplit(|byte| *byte == b'\n') {
            if !visit(line) {
                break;
            }
        }
        Ok(())
    }

    fn append(&self, record: &[u8]) -> Result<(), OplogError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.append.take() {
            return Err(error);
        }
        let log = state.log.get_or_insert_with(Vec::new);
        if !log.is_empty() && !log.ends_with(b"\n") {
            log.push(b'\n');
        }
        log.extend_from_slice(record);
        log.push(b'\n');
        Ok(())
    }
}
