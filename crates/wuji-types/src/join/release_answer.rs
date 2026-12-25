use crate::RequestBase;
use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseAnswer {
    Released { from: Oid, to: Oid, base: RequestBase },
    NotOnPartners,
    Conflicted { files: Vec<PathBuf> },
}
