use crate::hotfix::HotfixOutcome;
use crate::landing::CheckedPublish;
use gitio::{Oid, PushRefusal};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixJudged {
    Checked(CheckedPublish<HotfixOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
    PushRefused { refname: String, refusal: PushRefusal },
}
