use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BranchPush {
    AlreadyThere { id: Oid },
    Pushed { id: Oid, kept: Option<String> },
    NotVerified { remote_id: Option<Oid> },
    RemoteAhead { remote_id: Oid },
    Diverged { remote_id: Option<Oid>, missing_here: bool },
    RemoteRefused { why: String },
    LocalHookRefused { output: Vec<String> },
    Unreachable { reason: String },
    Failed { reason: String },
}
