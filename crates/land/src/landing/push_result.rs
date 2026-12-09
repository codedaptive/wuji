//! PushResult: what push_moving's push came to. A bare type, checked through the publish answers: in
//! tests/publish_zit/publishing.rs, publish_moves_the_remote_then_the_local_origin_and_cleans_up exercises Pushed and
//! a_remote_moved_while_the_push_was_refused_answers_origin_moved Moved; Stood is reached only after a refused push
//! under publish_with_push_judged, whose answers RemoteBehind and RemoteDiverged catch_up.rs checks.

use crate::landing::RemoteStand;

/// Pushed: the remote's origin branch is at or past the landed commit (pushed now, or found there after a refused
/// push). Moved: the push did not go through and the remote's origin branch is neither at the push's lease nor at or
/// past the landed commit (whether git's lease or the guard refused it); when push_moving judges, it also contains the
/// landing's expected origin. Stood: push_moving was asked to judge, and the remote is behind expected or diverged
/// from it (judge_remote).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PushResult {
    Pushed,
    Moved,
    Stood(RemoteStand),
}
