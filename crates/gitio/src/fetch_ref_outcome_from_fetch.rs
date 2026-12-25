//! fetch_ref_outcome_from_fetch: ccvcslib's answer to question 68 (`fetch_ref`) as gitio's FetchRefOutcome.

use ccvcslib::FetchOutcome;
use wuji_types::FetchRefOutcome;

/// Fetched is Fetched; MissingSource is MissingSource.
pub(crate) fn fetch_ref_outcome_from_fetch(outcome: FetchOutcome) -> FetchRefOutcome {
    match outcome {
        FetchOutcome::Fetched => FetchRefOutcome::Fetched,
        FetchOutcome::MissingSource => FetchRefOutcome::MissingSource,
    }
}
