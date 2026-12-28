use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishJudged {
    Published { origin: Oid, pushed: bool },
    OriginMoved { found: Oid },
    NothingToPublish,
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
}
