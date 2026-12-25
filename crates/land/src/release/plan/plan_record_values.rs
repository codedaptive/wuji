use super::{RecordFields, RunEnding};

pub(crate) fn plan_record_values(fields: &RecordFields) -> Vec<(String, String)> {
    let version = fields.version.iter().map(|v| ("release.version", format!("{}.{}", v.major, v.minor)));
    let policy = fields.policy_commit.iter().map(|id| ("release.policy", id.to_string()));
    let remotes = fields.remotes.iter().map(|remote| ("release.remote", remote.clone()));
    let starts = fields.starts.iter().map(|(role, id)| ("release.start", format!("{role}={id}")));
    let step = std::iter::once(("release.step", fields.step.word().to_string()));
    let ending = fields.ending.iter().map(|ending| ("release.ending", ending_word(*ending).to_string()));
    let finishes = fields.finishes.iter().map(|op_id| ("release.finishes", op_id.clone()));
    version
        .chain(policy)
        .chain(remotes)
        .chain(starts)
        .chain(step)
        .chain(ending)
        .chain(finishes)
        .map(|(key, value)| (key.to_string(), value))
        .collect()
}

fn ending_word(ending: RunEnding) -> &'static str {
    match ending {
        RunEnding::Opened => "opened",
        RunEnding::AlreadyOpen => "already-open",
        RunEnding::Refused => "refused",
        RunEnding::DryRun => "dry-run",
        RunEnding::Stopped => "stopped",
    }
}
