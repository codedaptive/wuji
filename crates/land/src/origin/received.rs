use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Received {
    Landed,
    Moved { found: Option<Oid> },
    Refused { refname: String, refusal: String },
}
