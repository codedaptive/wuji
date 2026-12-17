//! What one `ccwuji folder` line asks for: its sub-verb and that sub-verb's words.
//! A bare type; parse_folder_args_tests exercises it.

use std::path::PathBuf;

use crate::args::CutPartner;

/// `Zone`: make or refill `zone`'s folder at `path`, its branch started at `start` when it does not exist yet.
/// `Restart`: keep the old zone tip and start the standing folder again at `start`.
/// `Request`: make request `request`'s folder at `path`, on `paths`, cut from `zone`'s branch, or with `partners`
/// (in the order given, each a zone or a request of one) from a merge of `zone`'s branch with each partner's side.
/// `Remove`: remove the folder at `path`; with `drop`, drop the request folder there, keeping under
/// refs/wuji/dropped/ the unjoined branch and unsaved work a plain remove refuses over. `Refresh`: set the zone
/// folder at `path` to its zone's current paths and bring it to its zone branch's tip, or with `partners` (zones, in
/// the order given) put it on a merge of that tip with each partner zone's tip. `Release`: take the request folder
/// at `path` off its partners. `Widen`: add `paths` to the cone of the folder at `path` for a run. `Narrow`: set
/// that cone back to what the folder's record asks.
/// `Attempts`: make `n` attempt folders of the current request folder under `dir`. `Keep`: keep attempt `k`.
/// `Drop`: drop every attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    Zone { zone: String, path: PathBuf, start: Option<String> },
    Restart { zone: String, start: String },
    Request { zone: String, request: String, path: PathBuf, paths: Vec<String>, partners: Vec<CutPartner> },
    Remove { path: PathBuf, drop: bool },
    Refresh { path: PathBuf, partners: Vec<String> },
    Release { path: PathBuf },
    Widen { path: PathBuf, paths: Vec<String> },
    Narrow { path: PathBuf },
    Attempts { n: u32, dir: PathBuf },
    Keep { k: u32 },
    Drop,
}
