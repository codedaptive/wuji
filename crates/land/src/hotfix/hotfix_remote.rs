use crate::landing::RemoteStand;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HotfixRemote {
    Landed,
    Push { lease: Option<Oid> },
    TakeIn,
    Stood(RemoteStand),
}
