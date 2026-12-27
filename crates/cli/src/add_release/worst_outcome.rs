use super::{outcome_exit, ReleaseOutcome};

pub(crate) fn worst_outcome(outcomes: &[ReleaseOutcome]) -> Option<ReleaseOutcome> {
    outcomes.iter().copied().fold(None, |worst, outcome| match worst {
        Some(worst) if outcome_exit(worst) as i32 >= outcome_exit(outcome) as i32 => Some(worst),
        _ => Some(outcome),
    })
}
