use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::after_replay::after_replay;
use crate::after_replay_step::AfterReplayStep;
use crate::base_values::base_values;
use crate::decide_join::decide_join;
use crate::fast_forward_op::fast_forward_op;
use crate::join_decision::JoinDecision;
use crate::join_read::JoinRead;
use crate::op_applied::op_applied;
use crate::pause::pause;
use crate::rebase_op::rebase_op;
use crate::replay_range_start_with_origin::replay_range_start_with_origin;
use crate::replay_settling::replay_settling;
use wuji_types::{JoinAnswer, RequestBase, JoinRunError, Oid, ProtectedRef, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn join_recording<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    target_ref: &str,
    request_ref: &str,
    actor: &str,
    start_base: Option<&Oid>,
    before: Option<&RequestBase>,
    origin: Option<&Oid>,
    receipts: &Receipts,
) -> Result<Settled<JoinAnswer>, JoinRunError> {
    let zone_tip = git
        .read_ref(target_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::ZoneMissing(target_ref.to_string()))?;
    let request_tip = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let fork = git.merge_base(&request_tip, &zone_tip).map_err(JoinRunError::Git)?;
    let read = JoinRead { zone_tip, request_tip, fork };
    match decide_join(&read) {
        JoinDecision::Joined => Ok(Settled {
            answer: JoinAnswer::Joined {
                zone_ref: target_ref.to_string(),
                request_tip: read.request_tip,
            },
            settled: Vec::new(),
        }),
        JoinDecision::FastForward { from, to } => {
            let op = fast_forward_op(target_ref, &from, &to, log.new_op_id(), actor, log.unix_now());
            let protected = [ProtectedRef { refname: target_ref.to_string(), by: "join".to_string() }];
            op_applied(log.apply_protected(&op, &protected))?;
            Ok(Settled {
                answer: JoinAnswer::FastForwarded {
                    zone_ref: target_ref.to_string(),
                    from,
                    to,
                },
                settled: Vec::new(),
            })
        }
        JoinDecision::Replay { base, onto } => {
            let start = replay_range_start_with_origin(git, &read.zone_tip, origin, &read.request_tip, start_base)
                .map_err(JoinRunError::Git)?
                .unwrap_or(base);
            let replayed =
                replay_settling(git, fs, &start, request_ref, &onto, receipts).map_err(JoinRunError::Replay)?;
            let answer = match after_replay(request_ref, &read.request_tip, &onto, &[], None, before, replayed.answer) {
                AfterReplayStep::Rebase { from, to } => {
                    let op = rebase_op(request_ref, &from, &to, &onto, log.new_op_id(), actor, log.unix_now());
                    let after = RequestBase { base: onto, partners: vec![] };
                    let values = before.map_or_else(Vec::new, |before| base_values(before, &after));
                    op_applied(log.apply_with_values(&op, &values).map(|valued| valued.outcome))?;
                    JoinAnswer::Rebased {
                        request_ref: request_ref.to_string(),
                        from,
                        to,
                        folder_tree: None,
                        not_replayed: vec![],
                    }
                }
                AfterReplayStep::Pause(state) => pause(git, fs, folder, state, vec![])?,
            };
            Ok(Settled { answer, settled: replayed.settled })
        }
        JoinDecision::Unrelated => Err(JoinRunError::Unrelated {
            zone_ref: target_ref.to_string(),
            request_ref: request_ref.to_string(),
        }),
    }
}
