use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckedPublish<T> {
    Done(T),
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
    OriginUnevidenced { found: Oid, names: Vec<String> },
}
