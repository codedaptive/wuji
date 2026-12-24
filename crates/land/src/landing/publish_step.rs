use crate::landing::RemoteStand;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PublishStep {
    Nothing,
    Push,
    Advance,
    Cleanup,
    FetchOrigin,
    BackOut { onto: Oid },
    RemoteMissing,
    PushOpen { op_id: String },
    Stood(RemoteStand),
    CatchUp { found: Option<Oid> },
}
