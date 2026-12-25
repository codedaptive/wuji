use crate::{CheckedPublish, Oid, PublishOutcome};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishJudged {
    Checked(CheckedPublish<PublishOutcome>),
    RemoteBehind { found: Option<Oid>, expected: Oid },
    RemoteDiverged { found: Oid, expected: Oid },
}
