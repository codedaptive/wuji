use crate::{LockError, OplogError};

#[derive(Debug)]
pub enum HeldLockError<E> {
    Lock(LockError),
    Oplog(OplogError),
    Work(E),
}
