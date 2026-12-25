use crate::RequestBase;
use crate::JoinAnswer;
use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BaseJoinAnswer {
    Plain(JoinAnswer),
    ZoneJoined { zone_ref: String, request_ref: String, from: Oid, request_from: Oid, to: Oid },
    Rebased { request_ref: String, from: Oid, to: Oid, base: RequestBase },
    PartnersConflicted { zone: String, files: Vec<PathBuf> },
    NothingToJoin { base: RequestBase },
}
