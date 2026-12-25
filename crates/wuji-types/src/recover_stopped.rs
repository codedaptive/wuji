use crate::{OpRecord, OplogError};

#[derive(Debug)]
pub struct RecoverStopped {
    pub closed: Vec<OpRecord>,
    pub error: OplogError,
}
