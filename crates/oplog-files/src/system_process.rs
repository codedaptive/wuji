use wuji_api::ThisProcess;
use wuji_types::LockError;

pub struct SystemProcess;

impl ThisProcess for SystemProcess {
    fn pid(&self) -> u32 {
        std::process::id()
    }

    fn host_name(&self) -> Result<String, LockError> {
        crate::host_name()
    }
}
