use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContinueLine {
    pub replay: Vec<Oid>,
    pub not_replayed: Vec<Oid>,
}
