use wuji_types::Oid;

use super::{JudgedStore, PinnedRole, ReleaseStore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LineDecision {
    Write { judged: Vec<JudgedStore>, starts: Vec<PinnedRole> },
    AlreadyOpen { judged: Vec<JudgedStore>, starts: Vec<PinnedRole>, finishes: Option<String> },
    PartlyOpen { pinned: Vec<PinnedRole>, judged: Vec<JudgedStore> },
    NoTag,
    PinConflict { branch: String, pinned: Oid, found: Oid, starts: Vec<PinnedRole>, judged: Vec<JudgedStore> },
    CopyConflict {
        store: ReleaseStore,
        branch: String,
        planned: Oid,
        found: Oid,
        starts: Vec<PinnedRole>,
        judged: Vec<JudgedStore>,
    },
}
