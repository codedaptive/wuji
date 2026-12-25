//! What a request folder stands on, as `ccwuji status` reports it: the record's base, its partners and which of them
//! moved since.
//! A bare type; with_base_status_tests exercises it.

use folders::RequestPartner;
use wuji_types::Oid;

/// `base` is the folder record's base; `partners` the partners merged into it, in record order, empty for a plain
/// request; `moved` the names of the partners whose side, as join reads it, is gone or no longer the recorded tip, in
/// record order: a zone partner `<zone>`, a request partner `<zone>/<request>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseStatus {
    pub base: Oid,
    pub partners: Vec<RequestPartner>,
    pub moved: Vec<String>,
}
