//! JoinState: what a conflicted join leaves for resolve in wuji-join.json. A declaration only;
//! after_replay_tests, encode_join_state_tests, decode_join_state_tests and state_base_after_tests exercise it.

use crate::request_base::RequestBase;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JoinState {
    pub(crate) request_ref: String,
    pub(crate) request_tip: Oid,
    pub(crate) onto: Oid,
    pub(crate) replayed_tip: Oid,
    pub(crate) commit: Oid,
    pub(crate) tree: Oid,
    pub(crate) remaining: Vec<Oid>,
    pub(crate) files: Vec<PathBuf>,
    pub(crate) all_files: Vec<PathBuf>,
    pub(crate) files_written: bool,
    pub(crate) rebased_to: Option<Oid>,
    pub(crate) folder_tree: Option<Oid>,
    pub(crate) base: Option<RequestBase>,
    pub(crate) base_before: Option<RequestBase>,
    pub(crate) resolutions: Vec<ResolutionPair>,
}
