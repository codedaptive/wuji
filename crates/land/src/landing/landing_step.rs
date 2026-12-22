use gitio::Oid;
use oplog::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LandingStep {
    Landed(Oid),
    Busy(ChangeId),
    NoState,
    Resume { from: Oid, to: Oid },
    Append { onto: Oid },
    Fresh,
}
