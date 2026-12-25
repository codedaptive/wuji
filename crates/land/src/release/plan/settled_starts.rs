use super::{IdSource, LineRole, PinnedRole, UnfinishedPlan};

pub(crate) fn settled_starts(
    roles: &[LineRole],
    given: Option<&[PinnedRole]>,
    plan: Option<&UnfinishedPlan>,
    defaults: Option<&[PinnedRole]>,
) -> Option<Vec<PinnedRole>> {
    if let Some(given) = given {
        return Some(given.to_vec());
    }
    let plan = plan?;
    let starts = roles.iter().enumerate().map(|(i, role)| match plan.starts.iter().find(|(name, _)| *name == role.role) {
        Some((name, id)) => {
            Some(PinnedRole { role: name.clone(), id: id.clone(), source: IdSource::UnfinishedPlan { at: plan.at } })
        }
        None => defaults.map(|defaults| defaults[i].clone()),
    });
    starts.collect()
}
