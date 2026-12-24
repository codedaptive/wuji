use crate::{JoinCall, JoinMemory, JoinMemoryAnswer as Answer};
use std::path::{Path, PathBuf};
use wuji_api::{GitRefs, JoinOps};
use wuji_types::{
    onto_found, tip_found, GitError, JoinError, JoinRunError, MappedReplay, MarkedFile, MergeTreeOutcome, Oid,
    Receipts, ReplayResult, Settled,
};

type Replay = Result<Settled<MappedReplay>, JoinError>;

fn range<G: ?Sized + GitRefs>(
    join: &JoinMemory<'_, G>, base: &Oid, tip: &Oid, onto: &Oid, method: &str,
    pick: impl FnMut(Answer) -> Result<Replay, Answer>,
) -> Replay {
    if tip != base {
        return join.take(method, pick);
    }
    let answer = MappedReplay { result: ReplayResult::Clean(onto.clone()), mapped: Vec::new() };
    Ok(Settled { answer, settled: Vec::new() })
}

impl<G: ?Sized + GitRefs> JoinOps for JoinMemory<'_, G> {
    fn replay_mapped(&self, base: &Oid, tip: &str, onto: &Oid, _: &Receipts) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMapped { base: base.clone(), tip: tip.to_string(), onto: onto.clone() });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        let tip_id = tip_found(self.git.read_ref(tip)?, tip)?;
        range(self, base, &tip_id, onto, "replay_mapped", |answer| match answer {
            Answer::ReplayMapped(result) => Ok(result),
            other => Err(other),
        })
    }

    fn replay_mapped_by_id(&self, base: &Oid, tip: &Oid, onto: &Oid, _: &Receipts) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMappedById { base: base.clone(), tip: tip.clone(), onto: onto.clone() });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        tip_found(self.git.rev_parse(tip.as_str())?, tip.as_str())?;
        range(self, base, tip, onto, "replay_mapped_by_id", |answer| match answer {
            Answer::ReplayMappedById(result) => Ok(result),
            other => Err(other),
        })
    }

    fn replay_mapped_continued(
        &self, onto: &Oid, commit: &Oid, resolved: &Oid, replayed_tip: &Oid, remaining: &[Oid], _: &Receipts,
    ) -> Replay {
        self.lock().calls.push(JoinCall::ReplayMappedContinued {
            onto: onto.clone(), commit: commit.clone(), resolved: resolved.clone(),
            replayed_tip: replayed_tip.clone(), remaining: remaining.to_vec(),
        });
        onto_found(self.git.rev_parse(onto.as_str())?, onto)?;
        self.take("replay_mapped_continued", |answer| match answer {
            Answer::ReplayMappedContinued(result) => Ok(result),
            other => Err(other),
        })
    }

    fn resolved_commit_of(&self, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError> {
        self.lock().calls.push(JoinCall::ResolvedCommitOf {
            commit: commit.clone(), replayed_tip: replayed_tip.clone(), resolved_tree: resolved_tree.clone(),
        });
        self.take("resolved_commit_of", |answer| match answer {
            Answer::ResolvedCommitOf(result) => Ok(result),
            other => Err(other),
        })
    }

    fn replay_range_start_with_origin(
        &self, zone_tip: &Oid, origin_tip: Option<&Oid>, request_tip: &Oid, base: Option<&Oid>,
    ) -> Result<Option<Oid>, GitError> {
        self.lock().calls.push(JoinCall::ReplayRangeStartWithOrigin {
            zone_tip: zone_tip.clone(), origin_tip: origin_tip.cloned(), request_tip: request_tip.clone(),
            base: base.cloned(),
        });
        self.take("replay_range_start_with_origin", |answer| match answer {
            Answer::ReplayRangeStartWithOrigin(result) => Ok(result),
            other => Err(other),
        })
    }

    fn settle_receipts(
        &self, onto: &Oid, outcome: MergeTreeOutcome, _: &Receipts,
    ) -> Result<Settled<MergeTreeOutcome>, JoinError> {
        self.lock().calls.push(JoinCall::SettleReceipts { onto: onto.clone(), outcome: outcome.clone() });
        if matches!(outcome, MergeTreeOutcome::Clean(_)) {
            return Ok(Settled { answer: outcome, settled: Vec::new() });
        }
        self.take("settle_receipts", |answer| match answer {
            Answer::SettleReceipts(result) => Ok(result),
            other => Err(other),
        })
    }

    fn read_marked_files(&self, folder: &Path, files: &[PathBuf]) -> Result<Vec<MarkedFile>, JoinRunError> {
        self.lock().calls.push(JoinCall::ReadMarkedFiles { folder: folder.to_path_buf(), files: files.to_vec() });
        self.take("read_marked_files", |answer| match answer {
            Answer::ReadMarkedFiles(result) => Ok(result),
            other => Err(other),
        })
    }

    fn write_conflicted_files(
        &self, folder: &Path, tree: &Oid, files: Vec<PathBuf>,
    ) -> Result<(Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>), JoinRunError> {
        self.lock().calls.push(JoinCall::WriteConflictedFiles { folder: folder.to_path_buf(), tree: tree.clone(), files });
        self.take("write_conflicted_files", |answer| match answer {
            Answer::WriteConflictedFiles(result) => Ok(result),
            other => Err(other),
        })
    }
}
