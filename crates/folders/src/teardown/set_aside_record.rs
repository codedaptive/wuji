//! SetAsideRecord: what a set-aside file holds (SPEC-folders WO-folders-8 "Set aside").
//! A bare type; encode_set_aside_record_tests and decode_set_aside_record_tests exercise it.

use std::path::PathBuf;

/// The op that set a folder aside (`op_id`, and its `key`), the folder's path as git listed it, and the path it was
/// renamed to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SetAsideRecord {
    pub(crate) op_id: String,
    pub(crate) key: String,
    pub(crate) folder: PathBuf,
    pub(crate) set_aside: PathBuf,
}
