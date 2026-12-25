use crate::HotfixOutcome;
use crate::HotfixRefusal;
use crate::CheckedPublish;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixJudged {
    Checked(CheckedPublish<HotfixOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
    PushRefused { refname: String, refusal: HotfixRefusal },
}
