//! PushResult: what push_moving's push came to. A bare type, checked through the publish answers: in
//! tests/publish_zit/publishing.rs, publish_moves_the_remote_then_the_local_origin_and_cleans_up exercises Pushed and
//! a_remote_moved_while_the_push_was_refused_answers_origin_moved Moved; Stood comes from push_moving judging a
//! refused push (push_landing, judged_remote_step) or from judged_remote_step's decide_hotfix_remote; a publish's
//! remote read before its push gives decide_publish's Stood step instead. The RemoteBehind and RemoteDiverged answers
//! are checked by publish_zit's catch_up.rs and hotfix_zit's judged_remote.rs.

use crate::landing::RemoteStand;

/// Pushed: the remote's origin branch is at or past the landed commit (pushed now, or found there after a refused
/// push). Moved: the push did not go through and the remote's origin branch is neither at the push's lease nor at or
/// past the landed commit (whether git's lease or the guard refused it), and it contains the landing's expected origin
/// (judge_remote). Stood: the remote is behind expected or diverged from it (judge_remote).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PushResult {
    Pushed,
    Moved,
    Stood(RemoteStand),
}
