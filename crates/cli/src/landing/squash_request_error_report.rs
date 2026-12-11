use land::SquashRequestError;

use super::squash_part_error_report::join_error_report;
use super::{hooked_squash_error_report, landing_refusal, landing_state_error_report};
use crate::report::Report;

pub(crate) fn squash_request_error_report(verb: &str, zone: &str, request: &str, error: &SquashRequestError) -> Report {
    let refname = format!("refs/wuji/request-squash/{zone}/{request}");
    match error {
        SquashRequestError::Squash(error) => hooked_squash_error_report(verb, error),
        SquashRequestError::State(error) => landing_state_error_report(verb, error),
        SquashRequestError::Join(error) => join_error_report(verb, error),
        SquashRequestError::OpFailed(record) => landing_refusal(
            verb,
            vec![format!("op {} moved nothing: {refname} was not at its expected value", record.op_id)],
            "the request squash ref",
            "repeat the same command; it reads the refs afresh".to_string(),
        ),
        SquashRequestError::OpRepeated(record) => landing_refusal(
            verb,
            vec![format!(
                "op key {} is already done in the op log, so this attempt did not move {refname}",
                record.key
            )],
            "the op log",
            "repeat the same command".to_string(),
        ),
    }
}
