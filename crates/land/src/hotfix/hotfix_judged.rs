use crate::hotfix::HotfixOutcome;
use crate::origin::HotfixRefusal;
use crate::landing::CheckedPublish;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HotfixJudged {
    Checked(CheckedPublish<HotfixOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
    PushRefused { refname: String, refusal: HotfixRefusal },
}
