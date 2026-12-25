use verbs::report::{failure_report, Report};
use wuji_types::SnapshotTarget;

pub fn request_of_target<'a>(
    target: &'a SnapshotTarget,
    verb: &str,
) -> Result<(&'a str, &'a str, &'a str), Report> {
    match target {
        SnapshotTarget::Request { zone, request, actor, .. } => {
            Ok((zone.as_str(), request.as_str(), actor.as_str()))
        }
        SnapshotTarget::Checkout { branch, .. } => {
            Err(failure_report(verb, &format!("{branch} is a checkout's branch, which has no zone or request")))
        }
    }
}
