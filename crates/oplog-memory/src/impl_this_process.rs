use crate::Memory;
use wuji_api::ThisProcess;
use wuji_types::LockError;

impl ThisProcess for Memory {
    fn pid(&self) -> u32 {
        self.lock().pid
    }

    fn host_name(&self) -> Result<String, LockError> {
        let mut state = self.lock();
        if let Some(error) = state.faults.host_name.take() {
            return Err(error);
        }
        let name = state.host.clone().map_err(LockError::HostUnknown)?;
        if name.is_empty() || name.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(LockError::HostUnknown(name));
        }
        Ok(name)
    }
}
