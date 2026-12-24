use crate::backup::Restored;
use wuji_types::{FetchRefOutcome, Oid};

pub(crate) fn restored_after_fetch(refname: String, outcome: FetchRefOutcome, fetched: Option<Oid>) -> Restored {
    match (outcome, fetched) {
        (FetchRefOutcome::Fetched, Some(oid)) => Restored::Created { refname, oid },
        (FetchRefOutcome::Fetched, None) | (FetchRefOutcome::MissingSource, _) => Restored::Vanished { refname },
    }
}
