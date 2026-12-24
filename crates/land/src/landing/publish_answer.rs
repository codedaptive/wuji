use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishAnswer {
    Published { origin: Oid },
    OriginMoved { found: Oid },
    NothingToPublish,
}
