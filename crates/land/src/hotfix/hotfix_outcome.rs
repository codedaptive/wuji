use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixOutcome {
    Published { origin: Oid, integration_followed: bool, pushed: bool },
    OriginMoved { found: Oid },
    NotOnOrigin { parents: Vec<Oid>, origin: Oid },
}
