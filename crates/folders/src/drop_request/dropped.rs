//! Dropped: what drop_request_set_aside did with a request folder.
//! A bare type; tests/folders/drop.rs checks each answer.

use std::path::PathBuf;

/// The answer of drop_request_set_aside.
/// - `Kept`: the folder, its branch and its snapshot ref are gone, and its work is kept under
///   `refs/wuji/dropped/<zone>/<request>/<op id>/`: `branch` names the ref at the branch's tip (Some when the branch was
///   not joined), `snapshot` the ref at the snapshot's commit (Some when the folder was present and not saved, or
///   gone with a snapshot whose tree differs from the branch tip's). At least one is Some.
/// - `Nothing`: the branch was joined and the folder saved, or gone with no snapshot to keep, so nothing needed
///   keeping; it was removed as remove does.
/// - `PartnerOf`: nothing changed, because each of `folders` (a request folder git lists, there or gone) has a record
///   naming this request as a partner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dropped {
    Kept { branch: Option<String>, snapshot: Option<String> },
    Nothing,
    PartnerOf { folders: Vec<PathBuf> },
}
