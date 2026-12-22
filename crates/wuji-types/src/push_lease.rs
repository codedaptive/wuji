use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushLease {
    Unleased,
    Absent,
    At(Oid),
}
