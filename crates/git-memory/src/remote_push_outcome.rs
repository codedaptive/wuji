use crate::object::Object;
use wuji_types::{Oid, PushLease, PushOutcome, PushRef, PushRefusal};

pub(crate) fn remote_push_outcome(
    current: Option<&Oid>, request: &PushRef, reachable_old: Option<&Object>,
) -> PushOutcome {
    if current == request.new.as_ref() {
        return PushOutcome::UpToDate;
    }
    match (&request.lease, current, &request.new) {
        (PushLease::Absent, None, _) => PushOutcome::Pushed,
        (PushLease::At(expected), Some(old), _) if old == expected => PushOutcome::Pushed,
        (PushLease::Unleased, Some(_), Some(_)) => {
            if matches!(reachable_old, Some(Object::Commit(..))) {
                PushOutcome::Pushed
            } else {
                PushOutcome::Refused(PushRefusal::NonFastForward)
            }
        }
        (PushLease::Unleased, _, _) => PushOutcome::Pushed,
        _ => PushOutcome::Refused(PushRefusal::StaleLease),
    }
}
