use wuji_types::Oid;

use crate::store::OplogError;

pub(crate) fn zero_oid_like(oid: &Oid) -> Result<Oid, OplogError> {
    Oid::parse(&"0".repeat(oid.as_str().len())).map_err(OplogError::Git)
}
