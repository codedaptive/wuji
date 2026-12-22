use wuji_types::LockError;

pub trait ThisProcess {
    fn pid(&self) -> u32;
    fn host_name(&self) -> Result<String, LockError>;
}
