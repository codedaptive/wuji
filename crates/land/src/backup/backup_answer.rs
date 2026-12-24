use crate::backup::{Backup, BackupError, PushPlan};
use wuji_types::{GitError, PushOutcome};

pub(crate) fn backup_answer(plan: PushPlan, outcomes: Vec<PushOutcome>) -> Result<Backup, BackupError> {
    if outcomes.len() != plan.push.len() {
        let message =
            format!("push answered {} outcomes for {} backup refs", outcomes.len(), plan.push.len());
        return Err(BackupError::Git(GitError::refusal(vec!["push".to_string()], message)));
    }
    let mut answer = Backup { pushed: Vec::new(), unchanged: plan.unchanged };
    for ((local, push_ref), outcome) in plan.push.into_iter().zip(outcomes) {
        match outcome {
            PushOutcome::Pushed => answer.pushed.push(local),
            PushOutcome::UpToDate => answer.unchanged.push(local),
            PushOutcome::Refused(refusal) => {
                return Err(BackupError::Refused { refname: push_ref.refname, refusal });
            }
        }
    }
    Ok(answer)
}
