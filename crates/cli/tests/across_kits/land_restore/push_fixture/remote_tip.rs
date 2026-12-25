use super::{Prepared, MAIN};
use wuji_api::GitRefs;
use wuji_types::Oid;

impl Prepared {
    pub fn remote_tip(&self) -> Option<Oid> { self.remote.read_ref(MAIN).unwrap() }
}
