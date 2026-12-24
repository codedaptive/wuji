use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Checkpoint {
    Pushed { id: Oid, kept: Option<String> },
    AlreadyThere { id: Oid },
    NotVerified { remote_id: Option<Oid> },
    Diverged { remote_id: Option<Oid>, missing_here: bool },
    RemoteRefused { why: String },
    Unreachable { reason: String },
    LocalHookRefused { output: Vec<String> },
    Failed { reason: String },
}
