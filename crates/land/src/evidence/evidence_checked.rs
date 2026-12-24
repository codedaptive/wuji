use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceChecked<T> {
    Done(T),
    NoRule,
    EvidenceMissing { commit: Oid, names: Vec<String> },
}
