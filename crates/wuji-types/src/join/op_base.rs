use crate::RequestBase;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpBase {
    Recorded { before: RequestBase, after: RequestBase },
    NotRecorded,
    Unreadable { reason: String },
}
