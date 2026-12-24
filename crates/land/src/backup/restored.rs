use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Restored {
    Created { refname: String, oid: Oid },
    Same { refname: String },
    Differs { refname: String, local: Oid, backup: Oid },
    Vanished { refname: String },
}
