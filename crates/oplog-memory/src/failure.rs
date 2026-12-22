use wuji_types::{LockError, OplogError};

#[derive(Debug)]
pub enum Failure {
    LogRead(OplogError),
    ReadBack(OplogError),
    Append(OplogError),
    Publish(LockError),
    LockRead(LockError),
    Remove(LockError),
    List(LockError),
    HostName(LockError),
    Fill(std::io::Error),
}
