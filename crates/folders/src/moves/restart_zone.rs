use std::path::Path;

use wuji_types::{Oid, ProtectedRef};

pub struct RestartZone<'a> {
    pub zone: &'a str,
    pub start: &'a Oid,
    pub origin_branch: &'a str,
    pub paths: &'a [String],
    pub actor: &'a str,
    pub key: Option<&'a str>,
    pub protected: &'a [ProtectedRef],
    pub receipts: &'a dyn Fn(&Path) -> bool,
}
