use wuji_types::Oid;

use super::ReleaseStore;
use crate::release::policy::{LineVersion, PolicyRefusal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseOutcome {
    Opened,
    AlreadyOpen,
    DryRun,
    Policy(PolicyRefusal),
    RefMissing { refname: String },
    UnknownRole { role: String },
    UnknownRevision { rev: String },
    NoVersion { looked_for: String, base: String, base_id: Oid },
    NoTagForVersion { version: LineVersion },
    LinePartlyOpen,
    PolicyChanged { planned_commit: Oid, planned_remotes: Vec<String>, commit: Oid, remotes: Vec<String> },
    PinConflict { branch: String, pinned: Oid, found: Oid },
    CopyConflict { store: ReleaseStore, branch: String, planned: Oid, found: Oid },
    RemoteUnreachable { remote: String },
    PushRefused { remote: String, refname: String, reason: String },
    PushFailed { remote: String, git_line: String },
    KeptChanging { branches: Vec<String> },
}
