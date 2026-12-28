use crate::HotfixRefusal;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixJudged {
    Published { origin: Oid, integration_followed: bool, pushed: bool },
    OriginMoved { found: Oid },
    NotOnOrigin { parents: Vec<Oid>, origin: Oid },
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
    PushRefused { refname: String, refusal: HotfixRefusal },
}
