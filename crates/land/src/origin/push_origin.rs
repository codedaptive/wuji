use super::{guarded_origin, push_guarded_origin, OriginPush};
use crate::landing::{push_moving, PushResult, PushStepError};
use gitio::Oid;

pub(crate) fn push_origin(
    push: &OriginPush<'_>,
    lease: Option<&Oid>,
    evidence: Vec<(String, Oid)>,
) -> Result<PushResult, PushStepError> {
    match guarded_origin(push.git, &push.refs.remote)? {
        Some(path) => push_guarded_origin(push, &path, lease, evidence),
        None => push_moving(
            push.git, push.common, push.refs, push.expected, lease, push.new, push.change_id, evidence, push.actor,
        ),
    }
}
