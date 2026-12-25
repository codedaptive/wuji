use crate::{Oid, OplogError};

pub fn zero_oid_like(oid: &Oid) -> Result<Oid, OplogError> {
    Oid::parse(&"0".repeat(oid.as_str().len())).map_err(OplogError::Git)
}
